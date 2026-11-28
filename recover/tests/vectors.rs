//! Recovers every official test vector and checks the result byte for byte.

use serde_json::Value;
use yourkeep_recover::{group_fragments, parse_fragment, recover_group, Error, Fragment, Group};

const VECTORS: &str = include_str!("../../test-vectors/vectors.json");

struct Vector {
    name: String,
    phrase: Option<String>,
    threshold: usize,
    fragments: Vec<Vec<u8>>,
    expected: Vec<u8>,
    filename: Option<String>,
    content_type: Option<String>,
}

fn vectors() -> Vec<Vector> {
    let all: Vec<Value> = serde_json::from_str(VECTORS).expect("valid JSON");
    assert!(all.len() >= 6, "expected at least 6 vectors");
    all.iter()
        .map(|v| Vector {
            name: v["name"].as_str().unwrap().to_string(),
            phrase: v["inputs"]["recovery_phrase"].as_str().map(str::to_string),
            threshold: v["parameters"]["threshold"].as_u64().unwrap() as usize,
            fragments: v["fragments"]
                .as_array()
                .unwrap()
                .iter()
                .map(|f| hex::decode(f["payload_hex"].as_str().unwrap()).unwrap())
                .collect(),
            expected: hex::decode(v["expected_output"]["plaintext_hex"].as_str().unwrap()).unwrap(),
            filename: v["expected_output"]["filename"]
                .as_str()
                .map(str::to_string),
            content_type: v["expected_output"]["content_type"]
                .as_str()
                .map(str::to_string),
        })
        .collect()
}

fn single_group(fragments: &[Vec<u8>]) -> Group {
    let parsed: Vec<Fragment> = fragments
        .iter()
        .map(|b| parse_fragment(b).unwrap())
        .collect();
    let mut groups = group_fragments(parsed);
    assert_eq!(groups.len(), 1);
    groups.remove(0)
}

#[test]
fn every_vector_recovers_from_all_fragments() {
    for v in vectors() {
        let g = single_group(&v.fragments);
        let out =
            recover_group(&g, v.phrase.as_deref()).unwrap_or_else(|e| panic!("{}: {e}", v.name));
        assert_eq!(out.bytes, v.expected, "{}", v.name);
        if v.filename.is_some() {
            assert_eq!(out.filename, v.filename, "{}", v.name);
        }
        if v.content_type.is_some() {
            assert_eq!(out.content_type, v.content_type, "{}", v.name);
        }
    }
}

#[test]
fn every_vector_recovers_from_any_threshold_subset() {
    for v in vectors() {
        let n = v.fragments.len();
        // Last `threshold` fragments (mostly parity), and a spread selection.
        let tail: Vec<Vec<u8>> = v.fragments[n - v.threshold..].to_vec();
        let spread: Vec<Vec<u8>> = (0..v.threshold)
            .map(|j| v.fragments[(j * n) / v.threshold].clone())
            .collect();
        for subset in [tail, spread] {
            let g = single_group(&subset);
            let out = recover_group(&g, v.phrase.as_deref())
                .unwrap_or_else(|e| panic!("{}: {e}", v.name));
            assert_eq!(out.bytes, v.expected, "{}", v.name);
        }
    }
}

#[test]
fn one_fragment_short_is_not_recoverable() {
    for v in vectors() {
        let g = single_group(&v.fragments[..v.threshold - 1]);
        assert!(!g.is_recoverable(), "{}", v.name);
        assert!(matches!(
            recover_group(&g, v.phrase.as_deref()),
            Err(Error::NotEnoughFragments { .. })
        ));
    }
}

#[test]
fn damaged_fragment_is_rejected_not_used() {
    for v in vectors() {
        let mut bad = v.fragments[0].clone();
        let last = bad.len() - 1;
        bad[last] ^= 0x01;
        assert!(parse_fragment(&bad).is_err(), "{}", v.name);
        // The remaining good fragments still recover when enough are left.
        if v.fragments.len() > v.threshold {
            let g = single_group(&v.fragments[1..]);
            assert_eq!(
                recover_group(&g, v.phrase.as_deref()).unwrap().bytes,
                v.expected
            );
        }
    }
}

#[test]
fn protected_vectors_need_the_right_phrase() {
    let wrong = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                 abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon art";
    for v in vectors().into_iter().filter(|v| v.phrase.is_some()) {
        let g = single_group(&v.fragments);
        assert_eq!(
            recover_group(&g, None),
            Err(Error::PhraseRequired),
            "{}",
            v.name
        );
        assert_eq!(
            recover_group(&g, Some(wrong)),
            Err(Error::WrongPhraseOrTampered),
            "{}",
            v.name
        );
        assert_eq!(
            recover_group(&g, Some("not a phrase")),
            Err(Error::InvalidPhrase),
            "{}",
            v.name
        );
        // Extra spaces and capitals are accepted.
        let messy = format!(
            "  {}  ",
            v.phrase
                .as_ref()
                .unwrap()
                .to_uppercase()
                .replace(' ', "   ")
        );
        assert_eq!(recover_group(&g, Some(&messy)).unwrap().bytes, v.expected);
    }
}

#[test]
fn split_vectors_need_no_phrase() {
    for v in vectors().into_iter().filter(|v| v.phrase.is_none()) {
        let g = single_group(&v.fragments);
        assert!(!g.needs_phrase());
        assert_eq!(recover_group(&g, None).unwrap().bytes, v.expected);
    }
}

#[test]
fn mixed_backups_are_grouped_separately() {
    let all = vectors();
    let mut parsed = Vec::new();
    for v in &all {
        parsed.extend(v.fragments.iter().map(|b| parse_fragment(b).unwrap()));
    }
    let groups = group_fragments(parsed);
    assert_eq!(groups.len(), all.len());
}

#[test]
fn non_fragments_are_rejected() {
    for junk in [
        &b""[..],
        b"YKFRG1",
        b"hello world",
        b"YKFRG1\xff\xff\xff\xff",
    ] {
        assert!(parse_fragment(junk).is_err());
    }
}
