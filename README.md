# TortOS Installer

> **This is RikuGame Installer,** the fork of Eric Reinsmidt's TortOS Installer
> for RikuGame ("ree-koo-gah-meh", リクガメ, Japanese for "tortoise"). It installs
> and updates RikuGame (TortOS on plastron for the Anbernic RG ARC-S) from
> RikuGame's releases, on the ARC-S only. For the TrimUI Brick and the GKD
> Pixel 2, use Eric Reinsmidt's TortOS Installer. [RIKUGAME.md](RIKUGAME.md)
> says what differs. It is not
> affiliated with Eric Reinsmidt: report its problems to RikuGame, not to him.

Puts [TortOS](https://github.com/ericreinsmidt/TortOS) on a microSD card for
the TrimUI Brick or the GKD Pixel 2, or updates a card that already has it
without touching the games, music and saves on it.

## Download

<!-- RikuGame: this fork's releases, for Windows and Linux -->
Get it from the [latest release](https://github.com/PitiBatou/TortOS-Installer/releases/latest):

| | |
|---|---|
| **Windows** 10 and 11 | `RikuGame-Installer-<version>-Windows.exe` |
| **Linux** (Debian, Ubuntu, Mint) | `RikuGame-Installer-<version>-amd64.deb` |
| **Linux** (Fedora) | `RikuGame-Installer-<version>-x86_64.rpm` |

The first time it opens:

- **Windows:** the exe needs nothing installed. If Windows says it protected
  your PC, choose *More info* and *Run anyway*. It asks to run as
  administrator, which writing a card needs.
<!-- RikuGame: the package's name -->
- **Linux:** install the package, `sudo apt install ./RikuGame-Installer-*.deb`
  or `sudo dnf install ./RikuGame-Installer-*.rpm`, and open RikuGame Installer
  from your apps. Writing a card asks for your password.

## Using it

Put the card in your computer. The installer finds it and reads what is on
it, then offers what fits:

- **Update** a card that already has TortOS: the newest TortOS goes on, and
  the games, music, saves and settings stay.
- **Fresh install** on any card: it is erased, and TortOS goes on.
- **Move to TortOS 2**, in place of Fresh install on a Brick card with
  TortOS 1.x: its saves, settings and BIOS files are kept on the computer, and
  when the card comes back after the Brick's first start, the installer offers
  to put them back. Games, music and audiobooks are erased with the card, so
  copy them off first; after the put-back the card stays in for them to go
  back on, and **Show the card** opens it.

TortOS is downloaded from its latest release on GitHub and checked against
the release's checksums before anything is written, and everything written is
read back. When it's done, it ejects the card, or says why it couldn't; after a
put-back, **Eject** does it once the games are back on.

Version 3 installs TortOS 2.0.0 and later, for both devices; TortOS 1.x was
version 2's.

## Building

<!-- RikuGame: the Windows exe and the Linux packages, built on Linux -->
The Windows exe and the Linux packages are built in Docker, by the Windows
and Linux steps of `tools/release.sh`: the exe with cargo-xwin, the packages
on Ubuntu 22.04 from `tools/linux.Dockerfile`. The tests run first, with
`cargo test` in `src-tauri`.

The fonts in `ui/fonts` are Josefin Sans (regular, and thin italic for the wordmark), under
the SIL Open Font License (`ui/fonts/OFL.txt`).

TortOS Installer is free software under the GNU General Public License, version 3
or any later version; see `LICENSE`. Versions up to 2.0.0 were MIT.

What it's built from that isn't its own (Tauri, every Rust crate in the apps,
with their licenses, and the fonts) is in `THIRD-PARTY.md`.
