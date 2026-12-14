package com.blaze.client;

import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keybinding.v1.KeyBindingHelper;
import net.fabricmc.fabric.api.client.rendering.v1.HudRenderCallback;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.option.KeyBinding;
import net.minecraft.client.util.InputUtil;
import net.minecraft.text.Text;
import org.lwjgl.glfw.GLFW;

public final class BlazeFabricClient implements ClientModInitializer {
    private static final BlazeClientSettings SETTINGS = new BlazeClientSettings();
    private static KeyBinding toggleHud;
    private static KeyBinding toggleFps;
    private static KeyBinding toggleCoordinates;

    @Override
    public void onInitializeClient() {
        SETTINGS.load();

        toggleHud = register("key.blaze.toggle_hud", GLFW.GLFW_KEY_H);
        toggleFps = register("key.blaze.toggle_fps", GLFW.GLFW_KEY_F8);
        toggleCoordinates = register("key.blaze.toggle_coordinates", GLFW.GLFW_KEY_F9);

        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            while (toggleHud.wasPressed()) {
                SETTINGS.hudEnabled = !SETTINGS.hudEnabled;
                SETTINGS.save();
                notify(client, "HUD", SETTINGS.hudEnabled);
            }
            while (toggleFps.wasPressed()) {
                SETTINGS.fpsEnabled = !SETTINGS.fpsEnabled;
                SETTINGS.save();
                notify(client, "FPS", SETTINGS.fpsEnabled);
            }
            while (toggleCoordinates.wasPressed()) {
                SETTINGS.coordinatesEnabled = !SETTINGS.coordinatesEnabled;
                SETTINGS.save();
                notify(client, "Coordinates", SETTINGS.coordinatesEnabled);
            }
        });

        HudRenderCallback.EVENT.register((drawContext, tickCounter) -> renderHud(MinecraftClient.getInstance(), drawContext));
    }

    private static KeyBinding register(String translationKey, int keyCode) {
        return KeyBindingHelper.registerKeyBinding(new KeyBinding(
                translationKey, InputUtil.Type.KEYSYM, keyCode, "key.categories.blaze"));
    }

    private static void notify(MinecraftClient client, String feature, boolean enabled) {
        if (client.player != null) {
            client.player.sendMessage(Text.literal("§6[BLAZE] §f" + feature + (enabled ? " enabled" : " disabled")), true);
        }
    }

    private static void renderHud(MinecraftClient client, net.minecraft.client.gui.DrawContext context) {
        if (!SETTINGS.hudEnabled || client.options.hudHidden || client.player == null || client.world == null) return;

        int x = 8;
        int y = 8;
        int lineHeight = 11;
        int color = 0xFFFF8A24;

        context.drawTextWithShadow(client.textRenderer, Text.literal("BLAZE CLIENT"), x, y, color);
        y += lineHeight + 2;

        if (SETTINGS.fpsEnabled) {
            context.drawTextWithShadow(client.textRenderer,
                    Text.literal("FPS: " + client.getCurrentFps()), x, y, 0xFFFFFFFF);
            y += lineHeight;
        }

        if (SETTINGS.coordinatesEnabled) {
            double px = client.player.getX();
            double py = client.player.getY();
            double pz = client.player.getZ();
            context.drawTextWithShadow(client.textRenderer,
                    Text.literal(String.format(java.util.Locale.ROOT, "XYZ: %.1f / %.1f / %.1f", px, py, pz)),
                    x, y, 0xFFFFFFFF);
        }
    }
}
