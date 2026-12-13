package com.blaze.client;

import net.fabricmc.loader.api.FabricLoader;

import java.io.IOException;
import java.io.Reader;
import java.io.Writer;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Properties;

/** Small persistent settings store; unknown future keys are safely ignored. */
final class BlazeClientSettings {
    private final Path file = FabricLoader.getInstance().getConfigDir().resolve("blaze-client.properties");

    boolean hudEnabled = true;
    boolean fpsEnabled = true;
    boolean coordinatesEnabled = true;

    void load() {
        if (!Files.isRegularFile(file)) return;
        Properties properties = new Properties();
        try (Reader reader = Files.newBufferedReader(file)) {
            properties.load(reader);
            hudEnabled = Boolean.parseBoolean(properties.getProperty("hud.enabled", "true"));
            fpsEnabled = Boolean.parseBoolean(properties.getProperty("hud.fps", "true"));
            coordinatesEnabled = Boolean.parseBoolean(properties.getProperty("hud.coordinates", "true"));
        } catch (IOException ignored) {
            // Defaults remain active if the settings file is unavailable.
        }
    }

    void save() {
        Properties properties = new Properties();
        properties.setProperty("hud.enabled", Boolean.toString(hudEnabled));
        properties.setProperty("hud.fps", Boolean.toString(fpsEnabled));
        properties.setProperty("hud.coordinates", Boolean.toString(coordinatesEnabled));
        try {
            Files.createDirectories(file.getParent());
            try (Writer writer = Files.newBufferedWriter(file)) {
                properties.store(writer, "BLAZE CLIENT settings");
            }
        } catch (IOException ignored) {
            // The current session still works if persistence is unavailable.
        }
    }
}
