# BLAZE LAUNCHER

**Minecraft: Java Edition on Android. Your worlds, your setup, your blaze.**

BLAZE LAUNCHER is an independent community fork of [CS Launcher Plus](https://github.com/craftstudioteam/CS-LAUNCHER-PLUS), built on its Android launcher foundation. The goal is to evolve the launcher with a distinct dark visual identity while preserving the upstream game engine, account, version, mod, and shader functionality.

> BLAZE LAUNCHER is an independent project. It is not affiliated with, endorsed by, or sponsored by Mojang Studios or Microsoft. Minecraft is a trademark of Microsoft.

## Project status

This repository is under active development. The `blaze/development` branch is the working branch for the BLAZE fork. Features listed below are planned unless they are already present in the inherited upstream code.

## Product direction

- **Platform:** Android
- **Visual direction:** Modern dark
- **Brand palette:** Ember orange `#FF5722`, flame orange `#FF8A3D`, charcoal `#171923`, elevated surface `#252938`
- **Tagline:** YOUR MINECRAFT. YOUR WORLD.

## Roadmap

1. Establish BLAZE branding and app identity.
2. Refresh the launcher home screen and navigation.
3. Improve profile creation, selection, and per-profile settings.
4. Polish Minecraft version management.
5. Improve mod and shader discovery/management while retaining upstream compatibility.
6. Organize performance settings into clear device-friendly presets.
7. Add user-selectable launcher backgrounds.
8. Present news and announcements in a dedicated feed.

## Build

The project uses the Gradle Android build system. From the repository root:

```bash
./gradlew :app_pojavlauncher:assembleDebug
```

The debug APK is normally written under:

```
app_pojavlauncher/build/outputs/apk/debug/
```

Use the Gradle wrapper and the Android SDK/NDK versions required by the project. A successful build has not yet been verified for this fork.

## Upstream and licensing

BLAZE is derived from [craftstudioteam/CS-LAUNCHER-PLUS](https://github.com/craftstudioteam/CS-LAUNCHER-PLUS). Preserve upstream copyright notices, third-party notices, and each component's applicable license when modifying or distributing this project. See [LICENSE](LICENSE) and [NOTICE](NOTICE).

The original project contains multiple components with different licensing terms; review the license files and component notices before redistributing binaries or source changes.
