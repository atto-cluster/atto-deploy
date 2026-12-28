# Testing

This repo is qualified by a Rust contract model plus an Atto fixture, per
the mandatory language policy in README.md: Rust and Atto are the only
implementation and testing languages, negative cases are required, skipped
cases never count as passing, and runs record exact revisions and outcomes.

## How to run

```bash
cargo test --all-targets
```

The CI contract workflow (`.github/workflows/contract.yml`) runs the same
command on every push and pull request.

## Rust contract model — `tests/model.rs`

A std-only model of the deploy contract: signed manifests, admission
gates, staged rollout and rollback promises. Each rule carries a positive
and a negative case:

- `signed_manifests_verify_and_unsigned_or_bad_signatures_do_not` — a
  manifest verifies only with a matching signature; the digest is a
  content address, so tampered content invalidates the signature.
- `gates_reject_backend_abi_schema_and_capabilities` — one gate
  rejection stops the rollout.
- `staged_rollout_halts_at_the_first_incompatible_node` — the rollout
  halts, it never skips ahead.
- `rollback_is_promised_only_where_migration_is_compatible` — rollback
  is promised conditionally.

Seeded tests use a deterministic LCG so a failure is replayable from the
same seed.

## Atto fixture — `atto/deploy.atto`

The same rules expressed in Atto. Marked NOT_EXECUTED: the Atto backend
for this repo is not yet verified, so the fixture is a written contract,
not a passing test, until a backend runs it. Outcomes will be recorded
here with the exact revision.

## Qualification areas

README.md names: interrupted rollout, rollback, mixed versions and
artifact corruption. Covered today by the gate, halt and rollback cases;
interrupted-rollout resumption is tracked as an issue in this repo.
