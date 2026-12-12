package dev.soho;

import java.io.*;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.security.*;
import java.util.*;
import java.util.concurrent.*;
import java.util.zip.GZIPOutputStream;
import net.minecraft.core.BlockPos;
import net.minecraft.server.MinecraftServer;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.state.BlockState;

public final class Recorder {
    private static volatile Recorder current;
    private static final ByteBuffer END = ByteBuffer.allocate(0);
    private final Path dir;
    private final ArrayBlockingQueue<ByteBuffer> ready = new ArrayBlockingQueue<>(512);
    private final ConcurrentLinkedQueue<ByteBuffer> spare = new ConcurrentLinkedQueue<>();
    private final Map<Object,Integer> dimensions = new IdentityHashMap<>();
    private final Map<UUID,Pose> players = new HashMap<>();
    private final Thread worker;
    private ByteBuffer buffer = ByteBuffer.allocate(65536);
    private volatile Throwable failure;
    private int tick;
    private boolean closed;
    private record Pose(int dim, double x, double y, double z, float yaw, float pitch) {}

    private Recorder(Path path) {
        dir = path;
        worker = new Thread(this::writeLoop, "Soho recorder");
        worker.setDaemon(true);
        worker.start();
    }

    public static void start(MinecraftServer server) {
        try {
            Path path = Path.of("soho-recordings", System.currentTimeMillis()+"-"+UUID.randomUUID());
            Files.createDirectories(path);
            try (var out = Files.newBufferedWriter(path.resolve("states.tsv"))) {
                for (BlockState state : Block.BLOCK_STATE_REGISTRY) {
                    out.write(Block.getId(state)+"\t"+state+"\n");
                }
            }
            Files.writeString(path.resolve("session.txt"), "soho-v1\nminecraft=26.3\nworld="+
                server.getWorldPath(net.minecraft.world.level.storage.LevelResource.ROOT).normalize().getFileName()+"\n");
            current = new Recorder(path);
            System.out.println("[Soho] Recording to "+path);
        } catch (Exception e) {
            System.err.println("[Soho] RECORDING DISABLED: "+e);
        }
    }

    private void fail(Throwable e) {
        if (failure == null) {
            failure = e;
            System.err.println("[Soho] RECORDING STOPPED. History incomplete: "+e);
            try { Files.writeString(dir.resolve("INCOMPLETE"), e.toString()); } catch (IOException ignored) {}
        }
    }

    private void send(ByteBuffer b) {
        try {
            while (failure == null && !ready.offer(b, 100, TimeUnit.MILLISECONDS)) {
                if (!worker.isAlive()) throw new IOException("writer stopped");
            }
        } catch (Exception e) { fail(e); }
    }

    private void flush() {
        if (buffer.position()==0) return;
        send(buffer.flip());
        buffer = spare.poll();
        if (buffer==null) buffer = ByteBuffer.allocate(65536);
    }

    private ByteBuffer event(int type, int length) {
        if (buffer.remaining() < length+5) flush();
        return buffer.put((byte)type).putInt(tick);
    }

    private int dimension(net.minecraft.world.level.Level level) {
        var key = level.dimension();
        Integer id = dimensions.get(key);
        if (id!=null) return id;
        int n = dimensions.size();
        var name = key.identifier().toString().getBytes(StandardCharsets.UTF_8);
        if (name.length>65000) throw new IllegalArgumentException("dimension name too long");
        event(1,8+name.length).putInt(n).putInt(name.length).put(name);
        dimensions.put(key,n);
        return n;
    }

    public static void block(ServerLevel level, BlockPos pos, BlockState before, BlockState after) {
        Recorder r = current;
        if (r==null || r.failure!=null) return;
        synchronized (r) {
            if (r.closed) return;
            try {
                int dim = r.dimension(level);
                r.event(2,24).putInt(dim).putInt(pos.getX()).putInt(pos.getY()).putInt(pos.getZ())
                    .putInt(Block.getId(before)).putInt(Block.getId(after));
            } catch (Exception e) { r.fail(e); }
        }
    }

    public static void tick(MinecraftServer server) {
        Recorder r = current;
        if (r==null || r.failure!=null) return;
        synchronized (r) {
            if (r.closed) return;
            try { r.sample(server); } catch (Exception e) { r.fail(e); }
        }
    }

    private void sample(MinecraftServer server) {
        if (!Boolean.getBoolean("soho.noPlayers")) {
            for (var player: server.getPlayerList().getPlayers()) {
                UUID id = player.getUUID();
                var pose = new Pose(dimension(player.level()), player.getX(), player.getY(), player.getZ(),
                    player.getYRot(), player.getXRot());
                if (pose.equals(players.put(id,pose))) continue;
                event(3,52).putLong(id.getMostSignificantBits()).putLong(id.getLeastSignificantBits())
                    .putInt(pose.dim).putDouble(pose.x).putDouble(pose.y).putDouble(pose.z)
                    .putFloat(pose.yaw).putFloat(pose.pitch);
            }
            players.keySet().removeIf(id -> {
                if (server.getPlayerList().getPlayer(id)!=null) return false;
                event(4,16).putLong(id.getMostSignificantBits()).putLong(id.getLeastSignificantBits());
                return true;
            });
        }
        event(5,8).putLong(System.currentTimeMillis());
        if (++tick % 20 == 0) flush();
    }

    public static void stop() {
        Recorder r = current;
        if (r==null) return;
        current = null;
        synchronized (r) {
            r.closed = true;
            r.flush();
            r.send(END);
        }
        try { r.worker.join(); }
        catch (InterruptedException e) { Thread.currentThread().interrupt(); r.fail(e); }
    }

    private void writeLoop() {
        try {
            for (int seq=0;;seq++) {
                ByteBuffer b = ready.take();
                if (b==END) break;
                String name = String.format(Locale.ROOT,"%08d.soh.gz",seq);
                Path tmp = dir.resolve(name+".part");
                long start = System.nanoTime(), bytes = 0;
                MessageDigest digest = MessageDigest.getInstance("SHA-256");
                try (var out = new GZIPOutputStream(new DigestOutputStream(
                        new BufferedOutputStream(Files.newOutputStream(tmp, StandardOpenOption.CREATE_NEW)), digest),65536,true)) {
                    out.write(new byte[]{'S','O','H',1});
                    while (b!=END) {
                        int n = b.remaining();
                        out.write(b.array(),0,n);
                        bytes += n;
                        spare.offer(b.clear());
                        if (ready.isEmpty()) out.flush();
                        if (bytes >= 128L*1024*1024 || System.nanoTime()-start>=900_000_000_000L) break;
                        b = ready.take();
                    }
                }
                Files.writeString(dir.resolve(name+".sha256"), HexFormat.of().formatHex(digest.digest())+"  "+name+"\n");
                Files.move(tmp,dir.resolve(name),StandardCopyOption.ATOMIC_MOVE);
                if (b==END) break;
            }
            Files.writeString(dir.resolve("CLOSED"), "clean shutdown\n");
        } catch (Throwable e) { fail(e); }
    }
}
