# Kizunami

Kizunami is a Windows app in development. The goal is to automatically track the anime you watch on your PC, wherever you watch it.

## Where it will work

- **First:** We'll test whether Kizunami can track episodes on Netflix and Crunchyroll. How to do this is still open, and support for either site is unconfirmed.
- **Next:** We'll test downloaded episodes played in VLC.
- **Later:** We'll explore other streaming sites such as Prime Video.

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
3. Test episode tracking on Netflix and Crunchyroll first, then with downloaded episodes in VLC.
4. Build the personal dashboard and prepare the first local release.
5. Explore optional syncing and additional streaming sites after the first release.

See the [milestones](https://github.com/Na3cy/kizunami/milestones) for details.
To get involved, read [Contributing](CONTRIBUTING.md) or [report a security problem privately](SECURITY.md).

## Licence

Kizunami is open source under the [MIT Licence](LICENSE).
