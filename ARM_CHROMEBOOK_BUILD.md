# BLAZE LAUNCHER — ARM Chromebook build

This repository has an experimental ARM Chromebook package target.

## Build

From the repository root, run:

```bash
./gradlew :app_pojavlauncher:assembleRelease -ParmChromebook=true
```

The target packages only `armeabi-v7a` native libraries and omits the x86/x86_64 emulator assets. The normal Android build remains unchanged.

## Important compatibility note

This is an **ARM 32-bit compatibility build**, not a native ARM64 build. The repository currently contains the required bundled prebuilt native libraries under `jniLibs/armeabi-v7a`, but does not contain a complete matching set under `jniLibs/arm64-v8a`. The ARM Chromebook build therefore depends on the device's ChromeOS Android environment supporting 32-bit ARM apps.

Some ARM Chromebooks support only 64-bit Android apps or may have other graphics/runtime limitations. Do not advertise this package as universally compatible or distribute it as stable until it has been installed and tested on representative ARM Chromebook hardware.

For Intel/AMD Chromebooks, use the existing x86-enabled Chromebook build:

```bash
./gradlew :app_pojavlauncher:assembleRelease -Pchromebook=true
```
