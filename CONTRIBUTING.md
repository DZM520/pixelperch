# Contributing to LumenPerch

Thanks for wanting to help! This repository is a custom enhanced build based on
[Rover1218/PixelPerch](https://github.com/Rover1218/PixelPerch) 1.3.0.

## Before you start

- **Found a bug?** [Open an issue](https://github.com/huuohuo/lumenperch/issues/new)
  with what you did, what happened, and your Windows version.
- **Found a security problem?** Don't open an issue; see [SECURITY.md](SECURITY.md).
- **Want to change something big?** Open an issue first so we can agree on the
  idea. LumenPerch tries to stay small and fast.

## Building

You need Windows 11, [Rust](https://rustup.rs) and the Visual Studio C++ build
tools.

```powershell
git clone https://github.com/huuohuo/lumenperch
cd lumenperch
cargo test
cargo build --release
```

`target\release\lumenperch.exe` is the app. How the code is put together is in
[CLAUDE.md](CLAUDE.md), written for people as well as for coding agents.

## Making a change

- Keep each pull request to one fix or one feature.
- `cargo test` must pass. Add tests for what you change: work out positions and
  decisions in plain functions and test those.
- Keep the style of the code around you. Comments are short and say *why*.
- Keep line endings as the file already has them; don't reformat whole files.
- Commit messages start with `feat:`, `fix:`, `docs:`, `test:`, `chore:` or
  `refactor:`.
- Never put anything from your own PC (names, files, Wi-Fi networks, window
  titles) into screenshots, tests or logs.

## Code of conduct

Please be kind and patient with everyone here. See
[CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
