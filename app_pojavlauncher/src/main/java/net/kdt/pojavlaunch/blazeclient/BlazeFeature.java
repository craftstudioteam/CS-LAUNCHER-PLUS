package net.kdt.pojavlaunch.blazeclient;

/** A toggleable feature owned by the BLAZE client layer. */
public abstract class BlazeFeature {
    private final String id;
    private final String displayName;
    private boolean enabled;

    protected BlazeFeature(String id, String displayName, boolean defaultEnabled) {
        if (id == null || id.trim().isEmpty()) throw new IllegalArgumentException("Feature id is required");
        if (displayName == null || displayName.trim().isEmpty()) throw new IllegalArgumentException("Feature name is required");
        this.id = id;
        this.displayName = displayName;
        this.enabled = defaultEnabled;
    }

    public final String getId() { return id; }
    public final String getDisplayName() { return displayName; }
    public final synchronized boolean isEnabled() { return enabled; }

    public final synchronized void setEnabled(boolean value) {
        if (enabled == value) return;
        enabled = value;
        if (value) onEnable(); else onDisable();
    }

    /** Called when the client enables this feature. */
    protected void onEnable() { }

    /** Called when the client disables this feature. */
    protected void onDisable() { }

    /** Called once per client tick while enabled. Keep this method lightweight. */
    public void onClientTick() { }
}
