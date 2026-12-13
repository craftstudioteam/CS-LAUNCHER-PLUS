# BLAZE CLIENT — versioned Fabric client

BLAZE CLIENT is built as a separate Fabric JAR for each Minecraft version. A single compiled JAR is not assumed to work across every Minecraft release: Minecraft internals, mappings, Fabric Loader and Fabric API can change between versions.

## Current implementation

The checked-in source currently targets **Minecraft 1.21.4** with the dependency versions in `gradle.properties`.

Features in this milestone:

- BLAZE-branded in-game HUD
- Live FPS display
- Player XYZ coordinates
- Settings persisted in `config/blaze-client.properties`
- Rebindable controls: H (HUD), F8 (FPS), F9 (coordinates)

## Build a version-specific JAR

Requires JDK 21 and internet access for Gradle dependency resolution. Use the official Fabric Maven metadata to choose a Yarn mapping, Loader and Fabric API release compatible with the exact Minecraft version.

From the repository root:

```sh
./gradlew -p blaze-client-fabric build \
  -Pminecraft_version=1.21.4 \
  -Pyarn_mappings=1.21.4+build.8 \
  -Ploader_version=0.16.10 \
  -Pfabric_version=0.119.4+1.21.4
```

Replace all four values together for another Minecraft release. The generated `fabric.mod.json` declares the exact Minecraft version used for that build, preventing the JAR from advertising blanket compatibility.

The output is in `blaze-client-fabric/build/libs/`. Build each target into a clean workspace or clean the build directory between targets so artifacts cannot be confused.

## Compatibility policy

- The default, source-configured target is 1.21.4.
- Other versions are build targets, not confirmed supported versions until their dependencies resolve, compilation succeeds, and the mod launches in that exact game version.
- A new Minecraft release may require source/API changes; changing Gradle properties alone does not guarantee compatibility.
- Versions without a compatible Fabric Loader/API release are not supported by this Fabric module.
- The launcher must select an artifact whose declared Minecraft version exactly matches the selected game version. It must not silently install a nearby version's JAR.

This is an original client-side mod. It does not replace or redistribute Minecraft or bypass account authentication.
