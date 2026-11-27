// The Anbernic RG ARC-S, beside the Brick and the Pixel 2: RikuGame, TortOS
// on plastron for that device, from RikuGame's own releases.
//
// Its card is laid out as the Pixel 2's from the bootloader to the end of the
// root (the bootloader from 32 KB, boot at sector 32768, root to sector
// 688128), with a GPT and a state partition after the root as on the Brick,
// then the games partition, TORTOS, that its first start adds. So a fresh
// install is the same whole-image write as the others', and an update is the
// Pixel 2's: from 32 KB through the root, partition 2, the card's own table,
// state partition and games partition left as they are.

/// Where RikuGame's releases are: each one's card image and SHA256SUMS
pub const RELEASES: &str = "PitiBatou/RikuGame";

/// This installer's own releases, for the notice that a newer one is out
pub const INSTALLER: &str = "PitiBatou/TortOS-Installer";
pub const INSTALLER_RELEASES: &str = "https://github.com/PitiBatou/TortOS-Installer/releases/latest";

/// The boot partition's label on a card with RikuGame's system
pub const BOOT_LABEL: &str = "ARCSBOOT";

/// A card image to use instead of downloading one, for trying out a build
/// before it is published
pub const IMAGE_ENV: &str = "RIKUGAME_IMAGE";

/// The ARC-S's card image in a release: RikuGame-v2.2.0-arcs.img.xz. The
/// version is TortOS's, which RikuGame's releases carry.
pub fn image_name(version: &str) -> String {
    format!("RikuGame-v{version}-arcs.img.xz")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_arc_s_image() {
        assert_eq!(image_name("2.2.0"), "RikuGame-v2.2.0-arcs.img.xz");
    }

    /// A card as a file, for the writer
    struct FileCard(std::fs::File);
    impl std::io::Read for FileCard {
        fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> { self.0.read(b) }
    }
    impl std::io::Write for FileCard {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> { self.0.write(b) }
        fn flush(&mut self) -> std::io::Result<()> { self.0.flush() }
    }
    impl std::io::Seek for FileCard {
        fn seek(&mut self, p: std::io::SeekFrom) -> std::io::Result<u64> { self.0.seek(p) }
    }
    impl crate::writer::Card for FileCard {
        fn sync(&mut self) -> std::io::Result<()> { self.0.sync_all() }
    }

    fn at(f: &mut std::fs::File, offset: u64, len: usize) -> Vec<u8> {
        use std::io::{Read, Seek, SeekFrom};
        let mut v = vec![0u8; len];
        f.seek(SeekFrom::Start(offset)).unwrap();
        f.read_exact(&mut v).unwrap();
        v
    }

    fn put(f: &mut std::fs::File, offset: u64, bytes: &[u8]) {
        use std::io::{Seek, SeekFrom, Write};
        f.seek(SeekFrom::Start(offset)).unwrap();
        f.write_all(bytes).unwrap();
    }

    /// A real RikuGame image on a 2 GB card made of a sparse file: the fresh
    /// install, the games partition added as the ARC-S's first start adds it
    /// (sfdisk, as plastron's init.d/datapart), something in the state and
    /// games partitions, then an update, which must leave both as they were
    /// and write boot and root as the image has them.
    /// RIKUGAME_TEST_IMAGE=RikuGame-v2.2.0-arcs.img.xz cargo test real_arc_s_card -- --ignored --nocapture
    #[test]
    #[ignore]
    fn real_arc_s_card() {
        use crate::writer::{fresh, update, SECTOR};
        let image = std::path::PathBuf::from(std::env::var("RIKUGAME_TEST_IMAGE").expect("RIKUGAME_TEST_IMAGE"));
        let len = crate::image::size(&image).unwrap();
        let open = || crate::image::open(&image);
        let path = std::env::temp_dir().join("rikugame-installer-card.img");
        let card_bytes = 2u64 << 30;
        let file = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&path).unwrap();
        file.set_len(card_bytes).unwrap();
        let mut card = FileCard(file);
        fresh(&mut card, &open, len, card_bytes, &mut |_| {}, &|| false).unwrap();

        let ok = std::process::Command::new("sh")
            .arg("-c")
            .arg(format!(
                "sfdisk --quiet --relocate gpt-bak-std {p} && echo 'start=720896, type=EBD0A0A2-B9E5-4433-87C0-68B6B72699C7, name=tortos' | sfdisk --quiet --append {p} && sfdisk -d {p}",
                p = path.display()
            ))
            .status()
            .unwrap();
        assert!(ok.success(), "sfdisk");

        let state = 688128 * SECTOR;
        let games = 720896 * SECTOR;
        let mut f = std::fs::OpenOptions::new().read(true).write(true).open(&path).unwrap();
        put(&mut f, state, &[0x5A; 4096]);
        put(&mut f, games, &[0xA5; 4096]);
        let table = at(&mut f, 0, 34 * SECTOR as usize);
        drop(f);

        let mut card = FileCard(std::fs::OpenOptions::new().read(true).write(true).open(&path).unwrap());
        let span = update(&mut card, &open, len, 32 * 1024, 2, &mut |_| {}, &|| false).unwrap();
        println!("update wrote {span:?}");
        assert_eq!((span.from, span.to), (32 * 1024, 688128 * SECTOR));

        let mut f = std::fs::File::open(&path).unwrap();
        assert_eq!(at(&mut f, 0, 34 * SECTOR as usize), table, "the card's table kept");
        assert_eq!(at(&mut f, state, 4096), vec![0x5A; 4096], "state partition kept");
        assert_eq!(at(&mut f, games, 4096), vec![0xA5; 4096], "games partition kept");
        let mut img = Vec::new();
        std::io::Read::read_to_end(&mut std::io::Read::take(open().unwrap(), span.to), &mut img).unwrap();
        assert!(at(&mut f, span.from, (span.to - span.from) as usize) == img[span.from as usize..], "boot and root as the image's");
        let _ = std::fs::remove_file(&path);
    }
}
