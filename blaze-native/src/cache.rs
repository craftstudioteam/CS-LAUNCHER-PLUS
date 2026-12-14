use rayon::prelude::*;
use rayon::ThreadPoolBuilder;
use sha1::{Digest, Sha1};
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct FileToVerify {
    pub path: PathBuf,
    /// Expected Minecraft SHA-1 digest, as 40 hexadecimal characters.
    pub expected_sha1: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerificationResult {
    pub path: PathBuf,
    pub valid: bool,
    pub actual_sha1: Option<String>,
}

/// Verify independent game assets concurrently on a bounded pool.
/// Each file is read only once and streamed in 256 KiB chunks.
pub fn verify_files(files: &[FileToVerify]) -> Vec<VerificationResult> {
    let worker_count = crate::recommended_worker_count();
    let pool = ThreadPoolBuilder::new()
        .num_threads(worker_count)
        .thread_name(|index| format!("blaze-hash-{index}"))
        .build();

    let verify = || {
        files
            .par_iter()
            .map(|item| {
                let actual = sha1_file(&item.path).ok();
                let valid = actual.as_ref().map_or(false, |digest| {
                    is_valid_digest(&item.expected_sha1)
                        && digest.eq_ignore_ascii_case(&item.expected_sha1)
                });
                VerificationResult {
                    path: item.path.clone(),
                    valid,
                    actual_sha1: actual,
                }
            })
            .collect()
    };

    match pool {
        Ok(pool) => pool.install(verify),
        Err(_) => files
            .iter()
            .map(|item| {
                let actual = sha1_file(&item.path).ok();
                let valid = actual.as_ref().map_or(false, |digest| {
                    is_valid_digest(&item.expected_sha1)
                        && digest.eq_ignore_ascii_case(&item.expected_sha1)
                });
                VerificationResult {
                    path: item.path.clone(),
                    valid,
                    actual_sha1: actual,
                }
            })
            .collect(),
    }
}

pub(crate) fn verify_one(path: &Path, expected: &str) -> bool {
    if !is_valid_digest(expected) {
        return false;
    }
    sha1_file(path)
        .map(|actual| actual.eq_ignore_ascii_case(expected))
        .unwrap_or(false)
}

fn is_valid_digest(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn sha1_file(path: &Path) -> std::io::Result<String> {
    let file = File::open(path)?;
    let mut reader = BufReader::with_capacity(256 * 1024, file);
    let mut hasher = Sha1::new();
    let mut buffer = [0_u8; 256 * 1024];

    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }

    Ok(hex::encode(hasher.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn rejects_invalid_digest_without_reading_file() {
        assert!(!verify_one(Path::new("/does/not/exist"), "not-a-sha1"));
    }

    #[test]
    fn verifies_known_sha1() {
        let mut path = std::env::temp_dir();
        path.push(format!("blaze-sha1-test-{}.tmp", std::process::id()));
        let mut file = File::create(&path).unwrap();
        file.write_all(b"abc").unwrap();
        drop(file);

        assert!(verify_one(&path, "a9993e364706816aba3e25717850c26c9cd0d89d"));
        let _ = std::fs::remove_file(path);
    }
}
