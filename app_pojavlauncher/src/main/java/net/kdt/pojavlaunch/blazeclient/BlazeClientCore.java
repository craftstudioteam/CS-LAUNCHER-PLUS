package net.kdt.pojavlaunch.blazeclient;

/**
 * Original BLAZE client-side feature core.
 *
 * This is the client layer, not a replacement Minecraft implementation.
 * A version-specific Minecraft/Fabric/Forge entrypoint must call start(),
 * tick(), and stop() from the appropriate game lifecycle callbacks.
 */
public final class BlazeClientCore {
    public static final String CLIENT_NAME = "BLAZE CLIENT";
    public static final String CLIENT_VERSION = "0.1.0-dev";

    private static final BlazeClientCore INSTANCE = new BlazeClientCore();

    private final BlazeFeatureRegistry features = new BlazeFeatureRegistry();
    private boolean started;

    private BlazeClientCore() {
        features.register(new BlazeFeature("client_hud", "BLAZE HUD", true) { });
        features.register(new BlazeFeature("fps_counter", "FPS Counter", true) { });
        features.register(new BlazeFeature("coordinates", "Coordinates", false) { });
        features.register(new BlazeFeature("performance_overlay", "Performance Overlay", false) { });
    }

    public static BlazeClientCore getInstance() { return INSTANCE; }
    public BlazeFeatureRegistry getFeatures() { return features; }

    public synchronized void start() { started = true; }
    public synchronized void stop() { started = false; }
    public synchronized boolean isStarted() { return started; }

    /** Invoke from the Minecraft client tick callback, not a background timer. */
    public void tick() {
        if (isStarted()) features.tickEnabledFeatures();
    }
}
