package smoke;

import net.fabricmc.loader.api.entrypoint.PreLaunchEntrypoint;
import java.nio.file.*;
import java.util.Arrays;

public final class Probe implements PreLaunchEntrypoint {
    public void onPreLaunch() {
        try {
            for(String name : new String[]{"net.minecraft.server.MinecraftServer", "net.minecraft.world.level.chunk.LevelChunk"}) {
                var cls=Class.forName(name,false,getClass().getClassLoader());
                if (Arrays.stream(cls.getDeclaredMethods()).noneMatch(m -> m.getName().contains("soho$")))
                    throw new AssertionError("Mixin missing: "+name);
            }
            Class<?> type=Class.forName("dev.soho.Recorder");
            var constructor=type.getDeclaredConstructor(Path.class);
            constructor.setAccessible(true);
            var path=Files.createTempDirectory(Path.of("."),"smoke");
            var recorder=constructor.newInstance(path);
            var current=type.getDeclaredField("current");
            current.setAccessible(true);
            current.set(null,recorder);
            var event=type.getDeclaredMethod("event",int.class,int.class);
            event.setAccessible(true);
            for (int i=0;i<10000;i++)
                ((java.nio.ByteBuffer)event.invoke(recorder,5,8)).putLong(i);
            type.getMethod("stop").invoke(null);
            if(!Files.exists(path.resolve("CLOSED"))) throw new AssertionError("Writer failed");
            System.out.println("SOHO PROBE OK "+path);
            System.exit(0);
        } catch (Exception e) {throw new RuntimeException(e);}
    }
}
