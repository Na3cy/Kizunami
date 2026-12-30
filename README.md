# Kizunami

Kizunami is a Windows app in development. The goal is to automatically track the anime you watch on your PC, wherever you watch it, starting with downloaded episodes and later streaming sites where possible.

## Where it will work

- **Downloaded episodes:** Files played in VLC will be one of the first sources Kizunami tracks.
- **Streaming sites:** Tracking on sites such as Netflix, Crunchyroll and Prime Video is planned for later. How tracking would work on each site is still open, and support for individual sites is unconfirmed.

## Status

The project is in setup. There is no app to install or run yet.

## Planned features

- See which episode you're on for each show.
- Count time spent watching, accounting for pauses, skips and rewatches.
- Correct a mistaken match or add an episode manually.
- Search your watch history and see hours watched and weekly streaks.
- Back up, restore and export your history.

## Technology

The planned Windows app uses Rust for tracking, Tauri 2 for the window and system tray, Svelte 5 with TypeScript for the interface, and SQLite for local storage.

## Privacy

The first version will keep your watch history and settings on your PC. It will work without an account, a server or a cloud service.

## Roadmap

1. Set up the project and development tools.
2. Build the Windows app, tray controls, storage and installer.
3. Test automatic tracking with downloaded episodes in VLC.
4. Build the personal dashboard and prepare the first local release.
5. Explore optional syncing and streaming sites after the first release.

See the [milestones](https://github.com/Na3cy/kizunami/milestones) for details.
To get involved, read [Contributing](CONTRIBUTING.md) or [report a security problem privately](SECURITY.md).

## Licence

Kizunami is open source under the [MIT Licence](LICENSE).
