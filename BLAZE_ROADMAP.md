# BLAZE LAUNCHER — Development roadmap

## Milestone 1: Foundation
- [x] Create `blaze/development` working branch.
- [x] Set the Gradle root project name to BLAZE LAUNCHER.
- [x] Set debug and release display names to BLAZE LAUNCHER.
- [x] Establish project README, identity, and roadmap.
- [ ] Verify Android debug build in CI.
- [ ] Replace launcher icon assets with original BLAZE artwork.

## Milestone 2: Launcher experience
- [ ] Audit existing home-screen activity, layouts, and navigation.
- [ ] Implement BLAZE dark surfaces and ember accent tokens.
- [ ] Refresh home screen without changing game-launch flow.
- [ ] Add a background picker with safe local image selection.

## Milestone 3: Profiles and game content
- [ ] Audit current profile model and persistence.
- [ ] Add profile switching and per-profile settings.
- [ ] Polish version selection and install status.
- [ ] Improve mod and shader management using supported loaders and formats.

## Milestone 4: Device and community
- [ ] Add performance presets with clear memory/render-distance guidance.
- [ ] Add an announcements feed with loading, empty, and offline states.
- [ ] Add regression tests for profile persistence and launch configuration.

## Compatibility rules
- Preserve upstream game engines and account sign-in behavior.
- Keep existing game data intact during upgrades.
- Do not bundle Minecraft game assets or bypass official account authentication.
- Keep upstream license and NOTICE files; retain third-party attributions.
- Do not publish a release APK until signing credentials are moved out of source control and a clean release key is configured.
