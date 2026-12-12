package dev.soho.mixin;

import com.llamalad7.mixinextras.injector.ModifyExpressionValue;
import dev.soho.Recorder;
import net.minecraft.core.BlockPos;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.chunk.LevelChunk;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;

@Mixin(LevelChunk.class)
abstract class ChunkMixin {
    @ModifyExpressionValue(method="setBlockState", at=@At(value="INVOKE",
        target="Lnet/minecraft/world/level/chunk/LevelChunkSection;setBlockState(IIILnet/minecraft/world/level/block/state/BlockState;)Lnet/minecraft/world/level/block/state/BlockState;"))
    private BlockState soho$write(BlockState previous, BlockPos pos, BlockState next, int flags) {
        if (previous != null && previous != next && ((LevelChunk)(Object)this).getLevel() instanceof ServerLevel level)
            Recorder.block(level, pos, previous, next);
        return previous;
    }
}
