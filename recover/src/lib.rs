//! Independent recovery for YourKeep fragments.
//!
//! Implements only the read side of YourKeep protocol v1, from the public
//! specification (`protocol/SPECIFICATION.md`):
//!
//! * Format 1.0 (Protect): Reed-Solomon + XChaCha20-Poly1305, needs the
//!   24-word recovery phrase.
//! * Format 1.1 (Split): Reed-Solomon only, no phrase.
//!
//! It shares no code with the YourKeep apps. It is checked against the
//! official test vectors in `test-vectors/vectors.json`.

use std::collections::BTreeMap;
use std::fmt;

use chacha20poly1305::{
    aead::{Aead, KeyInit, Payload},
    Key, XChaCha20Poly1305, XNonce,
};
use hkdf::Hkdf;
use reed_solomon_erasure::galois_8::ReedSolomon;
use serde::Deserialize;
use sha2::Sha256;
use uuid::Uuid;

/// `b"YKFRG1"`, the first 6 bytes of every fragment file.
pub const MAGIC: &[u8; 6] = b"YKFRG1";

/// Headers are small (about 140 bytes); anything larger is not a fragment.
const MAX_HEADER_LEN: usize = 64 * 1024;
/// GF(2^8) Reed-Solomon allows at most 256 shards in total.
const MAX_SHARDS: usize = 256;
const LENGTH_PREFIX: usize = 8;

const HKDF_SALT: &[u8] = b"yourkeep:v1";
const INFO_WRAP: &[u8] = b"yourkeep:v1:file-key-wrap";
const INFO_META: &[u8] = b"yourkeep:v1:recovery-metadata";
const AAD_PAYLOAD: &[u8] = b"yourkeep:v1:object-payload";

// ---------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Not a YourKeep fragment, or a damaged one.
    NotAFragment(String),
    /// Fewer valid fragments than the threshold.
    NotEnoughFragments {
        have: usize,
        need: usize,
    },
    /// Created with a format this tool does not know (never "corrupted").
    UnsupportedFormat {
        major: u16,
        minor: u16,
    },
    /// Format 1.0 needs the 24-word recovery phrase.
    PhraseRequired,
    /// The phrase is not 24 valid English BIP-39 words.
    InvalidPhrase,
    /// Decryption failed: wrong recovery phrase, or altered data.
    WrongPhraseOrTampered,
    /// Reconstructed data does not match its checksum.
    ChecksumMismatch,
    Malformed(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NotAFragment(why) => write!(f, "not a valid YourKeep fragment ({why})"),
            Error::NotEnoughFragments { have, need } => {
                write!(f, "not enough fragments: have {have}, need {need}")
            }
            Error::UnsupportedFormat { major, minor } => write!(
                f,
                "this backup uses format {major}.{minor}, which this tool does not support; \
                 it is not necessarily damaged. Use a newer or compatible implementation"
            ),
            Error::PhraseRequired => write!(f, "this backup needs its 24-word recovery phrase"),
            Error::InvalidPhrase => {
                write!(
                    f,
                    "the recovery phrase must be 24 valid English BIP-39 words"
                )
            }
            Error::WrongPhraseOrTampered => write!(
                f,
                "decryption failed: the recovery phrase does not match this backup, \
                 or the data was altered"
            ),
            Error::ChecksumMismatch => write!(f, "recovered data failed its checksum"),
            Error::Malformed(why) => write!(f, "malformed data ({why})"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

// ---------------------------------------------------------------------------
// Wire structures (Postcard, field order as in the specification)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct FragmentHeader {
    pub format_major: u16,
    pub format_minor: u16,
    pub job_id: Uuid,
    pub object_id: Uuid,
    pub fragment_set_id: Uuid,
    pub fragment_index: u16,
    pub fragment_count: u16,
    pub threshold: u16,
    pub payload_size: u64,
    pub object_checksum: [u8; 32],
    pub fragment_checksum: [u8; 32],
}

#[derive(Deserialize)]
struct EncryptedObject {
    format_major: u16,
    format_minor: u16,
    #[allow(dead_code)]
    object_id: Uuid,
    recovery_metadata_nonce: [u8; 24],
    payload_nonce: [u8; 24],
    encrypted_recovery_metadata: Vec<u8>,
    payload_ciphertext: Vec<u8>,
}

#[derive(Deserialize)]
struct RecoveryMetadata {
    encrypted_file_key: Vec<u8>,
    file_key_nonce: [u8; 24],
    payload_size: u64,
    plaintext_checksum: [u8; 32],
    content_type: Option<String>,
    filename: Option<String>,
}

#[derive(Deserialize)]
struct SplitObject {
    format_major: u16,
    format_minor: u16,
    #[allow(dead_code)]
    object_id: Uuid,
    payload_size: u64,
    plaintext_checksum: [u8; 32],
    content_type: Option<String>,
    filename: Option<String>,
    payload: Vec<u8>,
}

// ---------------------------------------------------------------------------
// Fragments and groups
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Fragment {
    pub header: FragmentHeader,
    pub shard: Vec<u8>,
}

/// Reads one fragment file. File names are never used.
pub fn parse_fragment(bytes: &[u8]) -> Result<Fragment> {
    if bytes.len() < MAGIC.len() + 4 || &bytes[..MAGIC.len()] != MAGIC {
        return Err(Error::NotAFragment("missing YKFRG1 signature".into()));
    }
    let len_bytes: [u8; 4] = bytes[6..10].try_into().expect("4 bytes");
    let header_len = u32::from_le_bytes(len_bytes) as usize;
    if header_len == 0 || header_len > MAX_HEADER_LEN || bytes.len() < 10 + header_len {
        return Err(Error::NotAFragment("bad header length".into()));
    }
    let header: FragmentHeader = postcard::from_bytes(&bytes[10..10 + header_len])
        .map_err(|_| Error::NotAFragment("unreadable header".into()))?;
    let shard = &bytes[10 + header_len..];
    if shard.len() as u64 != header.payload_size {
        return Err(Error::NotAFragment("truncated or extended".into()));
    }
    if blake3::hash(shard).as_bytes() != &header.fragment_checksum {
        return Err(Error::NotAFragment("fragment checksum mismatch".into()));
    }
    let (n, k, i) = (
        header.fragment_count as usize,
        header.threshold as usize,
        header.fragment_index as usize,
    );
    if k == 0 || k > n || n > MAX_SHARDS || i >= n {
        return Err(Error::NotAFragment("inconsistent fragment numbers".into()));
    }
    Ok(Fragment {
        header,
        shard: shard.to_vec(),
    })
}

/// All fragments that belong to one protected or split file.
#[derive(Debug, Clone)]
pub struct Group {
    pub job_id: Uuid,
    pub object_id: Uuid,
    pub fragment_set_id: Uuid,
    pub format_major: u16,
    pub format_minor: u16,
    pub threshold: usize,
    pub fragment_count: usize,
    pub object_checksum: [u8; 32],
    /// Distinct fragment indexes only.
    pub fragments: Vec<Fragment>,
}

impl Group {
    pub fn needs_phrase(&self) -> bool {
        (self.format_major, self.format_minor) == (1, 0)
    }
    pub fn is_supported(&self) -> bool {
        matches!((self.format_major, self.format_minor), (1, 0) | (1, 1))
    }
    pub fn is_recoverable(&self) -> bool {
        self.fragments.len() >= self.threshold
    }
}

/// Groups fragments by (job, object, fragment set). Fragments that disagree
/// with their group, and repeated indexes, are ignored.
pub fn group_fragments(fragments: Vec<Fragment>) -> Vec<Group> {
    let mut groups: BTreeMap<(Uuid, Uuid, Uuid), Group> = BTreeMap::new();
    for f in fragments {
        let h = &f.header;
        let g = groups
            .entry((h.job_id, h.object_id, h.fragment_set_id))
            .or_insert_with(|| Group {
                job_id: h.job_id,
                object_id: h.object_id,
                fragment_set_id: h.fragment_set_id,
                format_major: h.format_major,
                format_minor: h.format_minor,
                threshold: h.threshold as usize,
                fragment_count: h.fragment_count as usize,
                object_checksum: h.object_checksum,
                fragments: Vec::new(),
            });
        let consistent = h.format_major == g.format_major
            && h.format_minor == g.format_minor
            && h.threshold as usize == g.threshold
            && h.fragment_count as usize == g.fragment_count
            && h.object_checksum == g.object_checksum
            && g.fragments
                .first()
                .map_or(true, |first| first.shard.len() == f.shard.len());
        let duplicate = g
            .fragments
            .iter()
            .any(|e| e.header.fragment_index == h.fragment_index);
        if consistent && !duplicate {
            g.fragments.push(f);
        }
    }
    groups.into_values().collect()
}

// ---------------------------------------------------------------------------
// Recovery
// ---------------------------------------------------------------------------

/// A recovered file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recovered {
    pub bytes: Vec<u8>,
    /// Name stored inside the backup, if any. Untrusted: sanitize before use.
    pub filename: Option<String>,
    pub content_type: Option<String>,
}

/// Rebuilds the serialized object from at least `threshold` fragments.
fn reconstruct_object(group: &Group) -> Result<Vec<u8>> {
    if !group.is_recoverable() {
        return Err(Error::NotEnoughFragments {
            have: group.fragments.len(),
            need: group.threshold,
        });
    }
    let data = group.threshold;
    let parity = group.fragment_count - group.threshold;
    let mut shards: Vec<Option<Vec<u8>>> = vec![None; group.fragment_count];
    for f in &group.fragments {
        shards[f.header.fragment_index as usize] = Some(f.shard.clone());
    }
    if parity > 0 {
        let rs = ReedSolomon::new(data, parity)
            .map_err(|e| Error::Malformed(format!("Reed-Solomon setup: {e:?}")))?;
        rs.reconstruct_data(&mut shards)
            .map_err(|e| Error::Malformed(format!("Reed-Solomon: {e:?}")))?;
    }
    let mut encoded = Vec::new();
    for shard in shards.iter().take(data) {
        encoded.extend_from_slice(shard.as_ref().ok_or(Error::ChecksumMismatch)?);
    }
    if encoded.len() < LENGTH_PREFIX {
        return Err(Error::Malformed("too short".into()));
    }
    let len = u64::from_le_bytes(encoded[..LENGTH_PREFIX].try_into().expect("8 bytes"));
    let end = usize::try_from(len)
        .ok()
        .and_then(|l| l.checked_add(LENGTH_PREFIX))
        .filter(|&end| end <= encoded.len())
        .ok_or_else(|| Error::Malformed("bad length prefix".into()))?;
    let object = encoded[LENGTH_PREFIX..end].to_vec();
    if blake3::hash(&object).as_bytes() != &group.object_checksum {
        return Err(Error::ChecksumMismatch);
    }
    Ok(object)
}

/// Parses a 24-word phrase and returns the BIP-39 seed (empty passphrase).
pub fn phrase_seed(phrase: &str) -> Result<[u8; 64]> {
    let words: Vec<&str> = phrase.split_whitespace().collect();
    if words.len() != 24 {
        return Err(Error::InvalidPhrase);
    }
    let normalized = words.join(" ").to_lowercase();
    let mnemonic = bip39::Mnemonic::parse_in_normalized(bip39::Language::English, &normalized)
        .map_err(|_| Error::InvalidPhrase)?;
    Ok(mnemonic.to_seed_normalized(""))
}

fn derive_key(seed: &[u8; 64], info: &[u8]) -> [u8; 32] {
    let hk = Hkdf::<Sha256>::new(Some(HKDF_SALT), seed);
    let mut out = [0u8; 32];
    hk.expand(info, &mut out)
        .expect("32 bytes is a valid HKDF length");
    out
}

fn decrypt(key: &[u8; 32], nonce: &[u8; 24], ciphertext: &[u8], aad: &[u8]) -> Result<Vec<u8>> {
    XChaCha20Poly1305::new(Key::from_slice(key))
        .decrypt(
            XNonce::from_slice(nonce),
            Payload {
                msg: ciphertext,
                aad,
            },
        )
        .map_err(|_| Error::WrongPhraseOrTampered)
}

/// Recovers the file held by a group. `phrase` is needed for format 1.0.
pub fn recover_group(group: &Group, phrase: Option<&str>) -> Result<Recovered> {
    if !group.is_supported() {
        return Err(Error::UnsupportedFormat {
            major: group.format_major,
            minor: group.format_minor,
        });
    }
    let object = reconstruct_object(group)?;
    if group.needs_phrase() {
        let seed = phrase_seed(phrase.ok_or(Error::PhraseRequired)?)?;
        open_protected(&object, &seed)
    } else {
        open_split(&object)
    }
}

fn open_protected(object: &[u8], seed: &[u8; 64]) -> Result<Recovered> {
    let obj: EncryptedObject =
        postcard::from_bytes(object).map_err(|_| Error::Malformed("object".into()))?;
    if (obj.format_major, obj.format_minor) != (1, 0) {
        return Err(Error::UnsupportedFormat {
            major: obj.format_major,
            minor: obj.format_minor,
        });
    }
    let meta_key = derive_key(seed, INFO_META);
    let wrap_key = derive_key(seed, INFO_WRAP);
    let meta_bytes = decrypt(
        &meta_key,
        &obj.recovery_metadata_nonce,
        &obj.encrypted_recovery_metadata,
        INFO_META,
    )?;
    let meta: RecoveryMetadata =
        postcard::from_bytes(&meta_bytes).map_err(|_| Error::Malformed("metadata".into()))?;
    let file_key: [u8; 32] = decrypt(
        &wrap_key,
        &meta.file_key_nonce,
        &meta.encrypted_file_key,
        INFO_WRAP,
    )?
    .try_into()
    .map_err(|_| Error::WrongPhraseOrTampered)?;
    let plaintext = decrypt(
        &file_key,
        &obj.payload_nonce,
        &obj.payload_ciphertext,
        AAD_PAYLOAD,
    )?;
    if plaintext.len() as u64 != meta.payload_size
        || blake3::hash(&plaintext).as_bytes() != &meta.plaintext_checksum
    {
        return Err(Error::ChecksumMismatch);
    }
    Ok(Recovered {
        bytes: plaintext,
        filename: meta.filename,
        content_type: meta.content_type,
    })
}

fn open_split(object: &[u8]) -> Result<Recovered> {
    let obj: SplitObject =
        postcard::from_bytes(object).map_err(|_| Error::Malformed("object".into()))?;
    if (obj.format_major, obj.format_minor) != (1, 1) {
        return Err(Error::UnsupportedFormat {
            major: obj.format_major,
            minor: obj.format_minor,
        });
    }
    if obj.payload.len() as u64 != obj.payload_size
        || blake3::hash(&obj.payload).as_bytes() != &obj.plaintext_checksum
    {
        return Err(Error::ChecksumMismatch);
    }
    Ok(Recovered {
        bytes: obj.payload,
        filename: obj.filename,
        content_type: obj.content_type,
    })
}

/// A safe file name for a name stored inside a backup: no folders, no "..",
/// no control characters, no reserved characters on Windows.
pub fn safe_file_name(stored: Option<&str>, fallback: &str) -> String {
    let base = stored
        .unwrap_or("")
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("")
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*'))
        .collect::<String>();
    let base = base.trim().trim_end_matches('.').to_string();
    if base.is_empty() || base == "." || base == ".." {
        fallback.to_string()
    } else {
        base
    }
}
