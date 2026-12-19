//! Contract model for deployment: signed manifests gate activation, and
//! rollback is honest about irreversible state.
//!
//! Models the design constraints in README.md: immutable artifact digests
//! and versioned manifests that declare backend, ABI, schema and required
//! capabilities; separate distribution from activation; compatibility
//! gates; staged rollout; rollback must account for irreversible state
//! changes — do not promise rollback where migration is incompatible.
use std::collections::BTreeSet;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Backend { Atto, Wasm, Native }

/// A versioned manifest. Distribution and activation are separate: a
/// manifest can be present on a node and still fail its gate.
#[derive(Debug, PartialEq, Eq, Clone)]
struct Manifest {
    name: String,
    version: u64,
    digest: String, // immutable content address
    backend: Backend,
    abi: u32,
    schema: u32,
    caps: BTreeSet<String>,
    signature: Option<String>, // set only when signed with the release key
}

fn sign(m: &Manifest, key: &str) -> Manifest {
    let mut out = m.clone();
    out.signature = Some(format!("{key}:{digest}", digest = m.digest));
    out
}

/// Signature check: an unsigned manifest is never activated.
fn verify(m: &Manifest, key: &str) -> Result<(), String> {
    match &m.signature {
        None => Err("unsigned".into()),
        Some(sig) if sig == &format!("{key}:{}", m.digest) => Ok(()),
        Some(_) => Err("bad signature".into()),
    }
}

/// Compatibility gate: the manifest must declare a backend/ABI/schema the
/// node provides and every capability the node must support.
#[derive(Debug, PartialEq, Eq, Clone)]
enum Gate {
    Ready,
    WrongBackend,
    AbiMismatch,
    SchemaMismatch,
    MissingCap(String),
    Unsigned,
}

fn gate(m: &Manifest, backend: Backend, abi: u32, schema: u32, node_caps: &BTreeSet<String>) -> Gate {
    if m.signature.is_none() {
        return Gate::Unsigned;
    }
    if m.backend != backend {
        return Gate::WrongBackend;
    }
    if m.abi != abi {
        return Gate::AbiMismatch;
    }
    if m.schema != schema {
        return Gate::SchemaMismatch;
    }
    for cap in &m.caps {
        if !node_caps.contains(cap) {
            return Gate::MissingCap(cap.clone());
        }
    }
    Gate::Ready
}

/// Staged rollout: activate batch by batch. A batch whose first node fails
/// the gate halts the rollout at that batch — later batches never start.
fn rollout(m: &Manifest, nodes: &[(Backend, u32, u32, BTreeSet<String>)]) -> Result<usize, (usize, Gate)> {
    for (i, n) in nodes.iter().enumerate() {
        let (b, a, s, caps) = n;
        match gate(m, *b, *a, *s, caps) {
            Gate::Ready => {}
            g => return Err((i, g)),
        }
    }
    Ok(nodes.len())
}

/// Rollback: honest about irreversible state. A migration that is
/// incompatible with the previous version makes rollback irreversible.
#[derive(Debug, PartialEq, Eq)]
enum Rollback {
    Reverted,
    Irreversible(String),
}

fn rollback(migration_compatible: bool, reason: &str) -> Rollback {
    if migration_compatible {
        Rollback::Reverted
    } else {
        Rollback::Irreversible(reason.to_string())
    }
}

fn manifest() -> Manifest {
    Manifest {
        name: "orders".into(),
        version: 2,
        digest: "sha256:abc".into(),
        backend: Backend::Atto,
        abi: 1,
        schema: 3,
        caps: ["streaming".into(), "storage".into()].into_iter().collect(),
        signature: None,
    }
}

fn node() -> (Backend, u32, u32, BTreeSet<String>) {
    (Backend::Atto, 1, 3, ["streaming".into(), "storage".into()].into_iter().collect())
}

#[test]
fn signed_manifests_verify_and_unsigned_or_bad_signatures_do_not() {
    let m = manifest();
    assert!(verify(&m, "release-key").is_err()); // unsigned
    let s = sign(&m, "release-key");
    assert_eq!(verify(&s, "release-key"), Ok(()));
    assert_eq!(verify(&s, "other-key"), Err("bad signature".to_string()));
    // The digest is a content address: any content change yields a
    // different digest, and the old signature no longer matches it.
    let mut tampered = s.clone();
    tampered.digest = "sha256:def".into();
    assert_eq!(verify(&tampered, "release-key"), Err("bad signature".to_string()));
    // Re-signing the changed manifest restores verification.
    assert_eq!(verify(&sign(&tampered, "release-key"), "release-key"), Ok(()));
}

#[test]
fn gates_reject_backend_abi_schema_and_capabilities() {
    let m = sign(&manifest(), "k");
    assert_eq!(gate(&m, Backend::Atto, 1, 3, &node().3), Gate::Ready);
    assert_eq!(gate(&m, Backend::Wasm, 1, 3, &node().3), Gate::WrongBackend);
    assert_eq!(gate(&m, Backend::Atto, 2, 3, &node().3), Gate::AbiMismatch);
    assert_eq!(gate(&m, Backend::Atto, 1, 4, &node().3), Gate::SchemaMismatch);
    assert_eq!(gate(&m, Backend::Atto, 1, 3, &BTreeSet::new()), Gate::MissingCap("storage".into()));
    // Unsigned never activates, even on a fully compatible node.
    assert_eq!(gate(&manifest(), Backend::Atto, 1, 3, &node().3), Gate::Unsigned);
}

#[test]
fn staged_rollout_halts_at_the_first_incompatible_node() {
    let m = sign(&manifest(), "k");
    let nodes = vec![node(), node(), node()];
    assert_eq!(rollout(&m, &nodes), Ok(3));

    // One bad node in the middle halts the rollout there; later batches
    // never start (the result is the index of the first failure).
    let mut bad = node();
    bad.0 = Backend::Native;
    let nodes = vec![node(), bad, node()];
    assert_eq!(rollout(&m, &nodes), Err((1, Gate::WrongBackend)));
}

#[test]
fn rollback_is_promised_only_where_migration_is_compatible() {
    assert_eq!(rollback(true, ""), Rollback::Reverted);
    assert_eq!(
        rollback(false, "schema 3->4 rewrote stored offsets"),
        Rollback::Irreversible("schema 3->4 rewrote stored offsets".into())
    );
    // The reason is recorded, not dropped: an irreversible rollback must
    // say why.
    let r = rollback(false, "in-flight streams");
    assert_eq!(r, Rollback::Irreversible("in-flight streams".into()));
}