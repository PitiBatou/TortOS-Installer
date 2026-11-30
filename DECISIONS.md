# Decisions: TortOS Installer with the RG ARC-S

Why the ARC-S's part of the installer is the way it is. RIKUGAME.md maps where
we differ from upstream; RECORDS.md (outside the repos) keeps the full dated
history.

- **The ARC-S is a third device, beside upstream's two.** The Brick and the
  Pixel 2 stay as upstream has them, downloading upstream's releases, so the
  fork's changes are a device added rather than devices replaced, and
  upstream's work merges in with few conflicts.
- **An ARC-S update is the Pixel 2's.** RikuGame v2.2.0's image has the
  Pixel 2's bootloader start (32 KB) and its boot and root where the Pixel 2's
  are (sectors 32768 and 163840, root to 688128), read from the image's GPT.
  Behind the root come the state partition (688128, 16 MiB) and the games
  partition its first start adds (720896, the next 4 MiB boundary,
  plastron's `init.d/datapart`), both past what an update writes. The
  writer's layout check refuses a card whose partitions differ from the
  image's, so a future image with a bigger root asks for a fresh install
  rather than writing over the state partition.
- **RikuGame's releases are `PitiBatou/RikuGame`'s.** The repository is
  public: the installer asks GitHub's API for its latest release without
  signing in. `RIKUGAME_IMAGE` names a local image instead. The repository is
  one constant in `rikugame.rs`.
- **Its own name and identifier.** As upstream's identifier and package name,
  it would install over upstream's TortOS Installer and its newer-version
  notice would point at upstream's releases, which have no ARC-S.
- **Its own version numbers, from 1.0.0.** The fork's releases are its own,
  apart from upstream's; Cargo.toml's version carries a `RikuGame` marker.
