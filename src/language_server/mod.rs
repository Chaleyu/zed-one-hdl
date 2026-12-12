pub mod slang;
pub mod svls;
pub mod verible;
pub mod veridian;

use sha2::{Digest, Sha256};
use std::{fs, io, path::Path};
use zed_extension_api::{self as zed};

fn checksum(asset: &str) -> zed::Result<&'static str> {
    include_str!("executables.sha256")
        .lines()
        .filter_map(|line| line.split_once("  "))
        .find_map(|(hash, name)| (name == asset).then_some(hash))
        .ok_or_else(|| format!("missing checksum for {asset}"))
}

fn matches_hash(path: &Path, expected: &str) -> bool {
    let Ok(mut file) = fs::File::open(path) else {
        return false;
    };
    let mut hash = Sha256::new();
    io::copy(&mut file, &mut hash).is_ok() && format!("{:x}", hash.finalize()) == expected
}

fn ensure_binary(
    path: &Path,
    expected: &str,
    download: impl FnOnce() -> zed::Result<()>,
) -> zed::Result<()> {
    if matches_hash(path, expected) {
        return Ok(());
    }
    download()?;
    if !matches_hash(path, expected) {
        return Err(format!(
            "SHA-256 verification failed for {}",
            path.display()
        ));
    }
    Ok(())
}

pub trait LanguageServer {
    const LANGUAGE_SERVER_ID: &'static str;
    const DOWNLOAD_REPO: &'static str;
    const DOWNLOAD_TAG: &'static str;

    fn binary_name(os: zed::Os) -> String;
    fn binary_path(version: &str, os: zed::Os, arch: zed::Architecture) -> zed::Result<String>;
    fn asset_name(version: &str, os: zed::Os, arch: zed::Architecture) -> zed::Result<String>;
    fn asset_type(os: zed::Os) -> zed::Result<zed::DownloadedFileType> {
        Ok(match os {
            zed::Os::Mac | zed::Os::Linux => zed::DownloadedFileType::GzipTar,
            zed::Os::Windows => zed::DownloadedFileType::Zip,
        })
    }

    fn download_binary(
        &self,
        language_server_id: &zed::LanguageServerId,
        os: zed::Os,
        arch: zed::Architecture,
    ) -> zed::Result<String> {
        let name = Self::asset_name(Self::DOWNLOAD_TAG, os, arch)?;
        let hash = checksum(&name)?;
        let dir = format!("{}-{}", Self::LANGUAGE_SERVER_ID, Self::DOWNLOAD_TAG);
        let path = format!("{dir}/{}", Self::binary_path(Self::DOWNLOAD_TAG, os, arch)?);
        ensure_binary(Path::new(&path), hash, || {
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::CheckingForUpdate,
            );
            let release = zed::github_release_by_tag_name(Self::DOWNLOAD_REPO, Self::DOWNLOAD_TAG)?;
            let asset = release
                .assets
                .into_iter()
                .find(|asset| asset.name == name)
                .ok_or_else(|| format!("missing release asset {name}"))?;
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );
            zed::download_file(&asset.download_url, &dir, Self::asset_type(os)?)
        })?;
        if !matches!(os, zed::Os::Windows) {
            zed::make_file_executable(&path)?;
        }
        Ok(path)
    }

    fn get_binary(
        &self,
        language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<String> {
        let (os, arch) = zed::current_platform();
        // Each worktree can have its own PATH.
        if let Some(path) = worktree.which(&Self::binary_name(os)) {
            return Ok(path);
        }
        let result = self.download_binary(language_server_id, os, arch);
        let status = match &result {
            Ok(_) => zed::LanguageServerInstallationStatus::None,
            Err(err) => zed::LanguageServerInstallationStatus::Failed(err.clone()),
        };
        zed::set_language_server_installation_status(language_server_id, &status);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zed::{Architecture::*, Os::*};

    #[test]
    fn platform_matrix() {
        fn check<S: LanguageServer>(supported: usize) {
            let mut count = 0;
            for os in [Mac, Linux, Windows] {
                for arch in [Aarch64, X8664] {
                    if let Ok(name) = S::asset_name(S::DOWNLOAD_TAG, os, arch) {
                        let hash = checksum(&name).unwrap();
                        assert!(hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()));
                        let path = S::binary_path(S::DOWNLOAD_TAG, os, arch).unwrap();
                        assert!(path.ends_with(&S::binary_name(os)));
                        count += 1;
                    }
                }
            }
            assert_eq!(count, supported);
        }
        check::<verible::Verible>(5);
        check::<slang::Slang>(3);
        check::<svls::Svls>(4);
        check::<veridian::Veridian>(5);
        assert!(checksum("unknown").is_err());
    }

    #[test]
    fn reject_bad_download_and_refresh_stale_cache() {
        let dir = std::env::temp_dir().join(format!("zen-check-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("test-bin");
        let hash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert_eq!(
            ensure_binary(&path, hash, || Err("offline".into())).unwrap_err(),
            "offline"
        );
        let write = |bytes: &str| fs::write(&path, bytes).map_err(|e| e.to_string());
        assert!(ensure_binary(&path, hash, || write("bad")).is_err());
        ensure_binary(&path, hash, || write("abc")).unwrap();
        ensure_binary(&path, hash, || panic!("cache should be reused")).unwrap();
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
