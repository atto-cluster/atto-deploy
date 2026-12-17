# atto-deploy

> Distributed deployment for the Atto distributed computing platform.

**Status: proposed architecture and implementation roadmap.** Capabilities below are design targets, not claims of existing implementation or production qualification.

## Mission

Distribute and activate compatible actor artifacts. [Atto Cluster](https://github.com/atto-cluster/atto-cluster) extends [AttoLang](https://github.com/atto-lang) from local actors to multi-process, multi-machine and regional execution while preserving logical actor identities.

## Responsibilities

- Signed manifests
- content addressing
- staged rollout
- hot-loading
- rollback
- compatibility gates

## Architecture

Use immutable artifact digests and versioned manifests that declare backend, ABI, schema and required capabilities. Separate distribution from activation. Rollback must account for irreversible state changes; do not promise rollback where migration is incompatible.

The language and compiler repositories remain authoritative for guest-language semantics. Proxy actors provide location-transparent communication; Theatre and Stage govern execution and placement; Ensemble provides group membership and routing; Director provides supervision. Reuse those contracts rather than introducing competing actor systems. Cluster components communicate through versioned interfaces and explicit capabilities. Local fast paths must preserve observable remote-path semantics.

## Design constraints

- No unsigned activation or automatic incompatible state migration.
- Authenticate peers and authorize operations independently of network reachability.
- Bound memory, queues, decoding and concurrent work; propagate backpressure explicitly.
- Preserve isolated actor memory independence, including immutable guest backing. Shared-memory optimizations require compatible explicitly shared domains.
- Treat timeouts and partitions as ambiguous outcomes; distinguish admission, delivery and processing acknowledgments.
- Keep Atto Mini free of mandatory cluster dependencies.
- Support bare metal and ordinary cloud networks without mandatory Kubernetes or external brokers.
- Maintain backend-neutral contracts and explicit capability reporting.

## Implementation roadmap

1. Define artifact manifest.
2. verify signatures.
3. qualify staged rollout.

Subsequent milestones include integration with existing runtime components, mixed-backend execution, failure recovery and operational documentation. API names and packaging remain subject to design review.

## Verification and acceptance

Primary qualification areas: Interrupted rollout, rollback, mixed versions and artifact corruption.

- Add positive and negative tests for each normative behavior.
- Exercise actual independent processes and network connections where applicable, not only mocks.
- Record exact source revisions, backend versions, configuration, test commands and outcomes.
- Report skipped, unsupported and unexecuted cases separately from passing cases.
- Use deterministic simulation and formal models for relevant invariants, then connect counterexamples to executable regression tests.
- Measure latency distributions and resource usage before making performance claims.

## Getting started and contributing

This repository is being initialized. Build commands, installation instructions, supported platforms and executable examples will be documented when an implementation and verification workflow are available. Contributions should identify the contract being implemented, failure behavior, compatibility impact and reproducible acceptance tests. Open an issue for architectural changes that affect other components.

## Related repositories

- [atto-cluster](https://github.com/atto-cluster/atto-cluster)
- [atto-node](https://github.com/atto-cluster/atto-node)
- [atto-transport](https://github.com/atto-cluster/atto-transport)
- [atto-wire](https://github.com/atto-cluster/atto-wire)
- [atto-discovery](https://github.com/atto-cluster/atto-discovery)
- [atto-theatre](https://github.com/atto-cluster/atto-theatre)
- [atto-ensemble](https://github.com/atto-cluster/atto-ensemble)
- [atto-ingress](https://github.com/atto-cluster/atto-ingress)
- [atto-consensus](https://github.com/atto-cluster/atto-consensus)
- [atto-storage](https://github.com/atto-cluster/atto-storage)
- [atto-mesh](https://github.com/atto-cluster/atto-mesh)
- [atto-edge](https://github.com/atto-cluster/atto-edge)
- [atto-observability](https://github.com/atto-cluster/atto-observability)
- [atto-cluster-cli](https://github.com/atto-cluster/atto-cluster-cli)
- [atto-cluster-conformance](https://github.com/atto-cluster/atto-cluster-conformance)
- [atto-cluster-simulation](https://github.com/atto-cluster/atto-cluster-simulation)
- [atto-cluster-formal](https://github.com/atto-cluster/atto-cluster-formal)
- [atto-cluster-benchmarks](https://github.com/atto-cluster/atto-cluster-benchmarks)

## License

A license has not been selected in this README. Consult the repository's LICENSE file when one is published.

## Mandatory implementation and testing language policy

**Only Rust and Atto (AttoLang) are approved for implementation or testing.** This applies to production code, prototypes, executable fixtures, test harnesses, integration tests, fuzzers, simulations, benchmarks and executable verification tooling. No other programming language is approved for these purposes. Documentation, declarative configuration and non-executable data are not programming-language exceptions. External technology references do not authorize other implementation or testing languages.

## Messaging and discovery architecture

Support ZeroMQ-inspired brokerless direct messaging, optional active-active live and durable brokers, and hybrid routing through Proxy actors. Distinguish network, node, service, actor and capability discovery. Reuse Theatre and Ensemble for activation and routing. Multiple active brokers and shard leaders are supported; exclusive ownership requires fencing and one authoritative writer per shard. Multi-writer replication requires compatible data semantics. Delivery topology is independent of durability and acknowledgment guarantees. These are design targets.

## Mandatory deployment portability: OCI optional

Native host processes on bare metal and VMs, OCI containers, and mixed native/container clusters are first-class deployment modes. Docker, Kubernetes and containerd are optional, never prerequisites. Use identical wire protocols, logical identities, discovery, supervision and consensus semantics. Explicitly configure endpoints, credentials, persistent storage and resource limits; fail closed if required isolation is unavailable. Qualify native-only, OCI-only and mixed multi-process deployments, including restart and recovery. Only Rust and Atto are approved for implementation and executable testing. These are acceptance requirements, not verified support.
