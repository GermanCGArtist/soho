package dev.soho.mixin;

import dev.soho.Recorder;
import net.minecraft.server.MinecraftServer;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(MinecraftServer.class)
abstract class ServerMixin {
    @Inject(method="runServer", at=@At("HEAD"))
    private void soho$start(CallbackInfo ci) {
        Recorder.start((MinecraftServer)(Object)this);
    }

    @Inject(method="tickServer", at=@At("TAIL"))
    private void soho$tick(CallbackInfo ci) {
        Recorder.tick((MinecraftServer)(Object)this);
    }

    @Inject(method="stopServer", at=@At("TAIL"))
    private void soho$stop(CallbackInfo ci) {
        Recorder.stop();
    }
}
