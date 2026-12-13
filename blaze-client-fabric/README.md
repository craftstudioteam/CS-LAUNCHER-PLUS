# BLAZE CLIENT — Fabric milestone

Original client-side mod source for Minecraft Java Edition 1.21.4.

## Features in this milestone

- BLAZE-branded in-game HUD
- Live FPS display
- Player XYZ coordinates
- Settings persisted in `config/blaze-client.properties`
- Keyboard controls:
  - `H`: toggle the full HUD
  - `F8`: toggle FPS
  - `F9`: toggle coordinates

Keys can be rebound in Minecraft's Controls menu under **BLAZE CLIENT**.

## Build

Requires JDK 21 and internet access for Gradle dependency resolution.

```sh
gradle build
```

The mod JAR is written to `build/libs/`. Install it in a Minecraft 1.21.4 Fabric instance together with Fabric Loader and Fabric API.

## Scope

This is a real Fabric client mod module, separate from the Android launcher module. It does not replace or redistribute Minecraft. The launcher integration and packaging for the launcher's existing client installer are separate follow-up work.
