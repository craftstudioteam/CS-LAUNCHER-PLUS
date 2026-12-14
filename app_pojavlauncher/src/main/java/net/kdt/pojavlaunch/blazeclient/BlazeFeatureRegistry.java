package net.kdt.pojavlaunch.blazeclient;

import java.util.ArrayList;
import java.util.Collection;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.Map;

/** Ordered registry for original BLAZE client features. */
public final class BlazeFeatureRegistry {
    private final Map<String, BlazeFeature> features = new LinkedHashMap<>();

    public synchronized void register(BlazeFeature feature) {
        if (feature == null) throw new IllegalArgumentException("Feature cannot be null");
        if (features.containsKey(feature.getId())) {
            throw new IllegalArgumentException("Duplicate BLAZE feature id: " + feature.getId());
        }
        features.put(feature.getId(), feature);
    }

    public synchronized BlazeFeature get(String id) { return features.get(id); }

    public synchronized Collection<BlazeFeature> all() {
        return Collections.unmodifiableList(new ArrayList<>(features.values()));
    }

    public synchronized boolean setEnabled(String id, boolean enabled) {
        BlazeFeature feature = features.get(id);
        if (feature == null) return false;
        feature.setEnabled(enabled);
        return true;
    }

    public void tickEnabledFeatures() {
        for (BlazeFeature feature : all()) {
            if (feature.isEnabled()) feature.onClientTick();
        }
    }
}
