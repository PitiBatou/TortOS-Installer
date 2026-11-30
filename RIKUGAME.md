# RikuGame: TortOS Installer with the Anbernic RG ARC-S

This is the `arc-s-dev` branch of TortOS Installer, part of RikuGame
("ree-koo-gah-meh", リクガメ, Japanese for "tortoise"), a port of TortOS, diatom
and plastron to the Anbernic RG ARC-S. It is based on upstream's 3.0.0
(5636763).

This file maps where the branch differs from upstream, for merging.
[DECISIONS.md](DECISIONS.md) holds the reasons behind each choice.

## How the branch is laid out

- **Our own files:** `src-tauri/src/rikugame.rs` (the ARC-S's release, image
  name, boot label and test image), this file, `DECISIONS.md` and
  `tools/rikugame-marks.py`.
- **Upstream's files:** every change in code carries a `RikuGame` marker. The
  JSON files can't carry comments; their changes are listed below.

Upstream comes in by merge.

## The ARC-S, the one device shown

The page offers one device, the Anbernic RG ARC-S. RikuGame is made for the
ARC-S alone, and TortOS Installer is the one for the Brick and the Pixel 2.
The device stays the ARC-S whatever card is in. A card with TortOS for the
Brick or the Pixel 2 can't be updated here, and the page says whose it is; a
fresh install erases it for RikuGame. The code for the Brick and the Pixel 2
stays as upstream has it, unreached from the page.

An ARC-S card is known by its boot
partition's label, ARCSBOOT, and its games partition is TORTOS as on the
others. Its card image is RikuGame's, `RikuGame-v<version>-arcs.img.xz` from
the latest release of `PitiBatou/RikuGame`, checked against that release's
SHA256SUMS; `RIKUGAME_IMAGE` names a local image instead, as `TORTOS_IMAGE`
does for the Pixel 2. A fresh install writes the whole image, its GPT fitted
to the card; an update writes from 32 KB through the root, as the Pixel 2's.
The page names what an ARC-S card holds RikuGame, and asks each device's
latest release once that device is chosen.

- **Ours:** `src-tauri/src/rikugame.rs`.
- **Hooks:**
  - `src-tauri/src/cards.rs`: `Device::ArcS`, and ARCSBOOT in `system_of`.
  - `src-tauri/src/release.rs`: `asset` and `latest` take the device.
  - `src-tauri/src/main.rs`: the device by name (`device_named`) in
    `latest_tortos`, `start`, `run` and `write`; `local_release` per device;
    the ARC-S's update as the Pixel 2's.
  - `ui/index.html`, `ui/style.css`: the ARC-S's button alone, one to a row.
  - `ui/app.js`: the device fixed to the ARC-S (`state`, `cardChanged`);
    `product()`, "RikuGame" on the ARC-S; `findLatest` and `showLatest` per
    device.
- **Checks:** `cargo test` in `src-tauri`: `reads_lsblk_arc_s` (cards.rs),
  `picks_the_arc_s_file` (release.rs), `the_arc_s_real_layout` (writer.rs),
  `names_the_arc_s_image` (rikugame.rs).

## Its name

The app is RikuGame Installer, so it installs beside upstream's TortOS
Installer rather than over it: the window and page title, the header's
wordmark ("RikuGame", in the wordmark's two colours), the identifier
`io.github.pitibatou.rikugame-installer`, the Linux package
`rikugame-installer`, and the notice of a newer installer, which reads this
fork's releases (`PitiBatou/TortOS-Installer`).

- **Hooks:** `ui/index.html`; `src-tauri/src/release.rs` (`INSTALLER`,
  `INSTALLER_RELEASES` from rikugame.rs); `tools/release.sh` (the repository,
  the files' names); `src-tauri/linux.desktop`.
- **Unmarked (JSON):** `src-tauri/tauri.conf.json` (`productName`,
  `identifier`, the window's `title`, `publisher`, `homepage`, the
  descriptions); `src-tauri/tauri.linux.conf.json` (`productName`).

## The README

The README's Download section names this fork's releases and files, for
Windows and Linux; its Building section gives the Windows and Linux builds.
Each change carries a `RikuGame` comment.

- **Hooks:** `README.md`.

## Checks

- `cd src-tauri && cargo test`, as upstream's `tools/release.sh` runs them.
- `python3 tools/rikugame-marks.py`: every change to an upstream file carries
  a marker, files wholly ours carry none.

## About this project

RikuGame was built with AI assistance throughout: the code, kernel and build
changes were written by AI coding agents (Anthropic's Claude Opus and Claude
Fable, via Claude Code), working under my direction. I chose the approach, made the design
decisions, and tested every change on real hardware, but I did not write the
code by hand, and it has not been reviewed line by line by an experienced
developer.

RikuGame is an unofficial personal port. It is not affiliated with or
endorsed by Eric Reinsmidt (TortOS, diatom, plastron), the ROCKNIX team, or
Anbernic. Please don't report RikuGame problems to them; their projects
aren't responsible for changes made here.

## Credits

TortOS Installer is Eric Reinsmidt's
(https://github.com/ericreinsmidt/TortOS-Installer), GPL-3.0-or-later; what it
is built from is in `THIRD-PARTY.md`. The RikuGame workspace's `CREDITS.md`
credits everything else RikuGame is built on.
