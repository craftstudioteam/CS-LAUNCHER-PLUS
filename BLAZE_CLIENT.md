# BLAZE CLIENT

BLAZE CLIENT is the original client-side feature layer being developed for BLAZE LAUNCHER.

## Current source foundation

The first implementation lives in the Android app's Java source tree:

- `BlazeClientCore`: client lifecycle and feature entry point.
- `BlazeFeature`: small, toggleable client feature contract.
- `BlazeFeatureRegistry`: ordered feature registry with duplicate-ID protection.

Built-in feature identifiers:

- `client_hud`
- `fps_counter`
- `coordinates`
- `performance_overlay`

## Integration status

This is an initial source foundation, not yet a running in-game client. The Minecraft runtime does not automatically discover Android app classes as a mod. A version-specific Fabric/Forge/NeoForge client entrypoint and a game-side HUD renderer are still required. Those pieces must be built against supported Minecraft mappings/APIs and packaged as a client mod before these features appear in-game.

The launcher can continue to provide the Android runtime. BLAZE owns the feature code and user experience. Minecraft game files and online authentication remain the user's licensed installation/account responsibility.

## Compatibility

The code intentionally uses Java 8 language features to match the current Android module compile options.
