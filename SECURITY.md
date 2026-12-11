# Security

## Controls

- Validate domain input and invariants before mutation.
- Keep the Rust crate network-independent.
- Authenticate requests in the deployment wrapper if an HTTP interface is added.
- Never log credentials, personal data, or full request bodies.
- Keep health and readiness responses non-sensitive.
- Use least-privilege filesystem and container permissions.

## Threat model

Untrusted clients can submit malformed, oversized, duplicated, or unauthorized
requests. The repository mitigates these by strict parsing, size limits,
idempotency checks, and optional bearer authentication. External persistence,
identity, and secret management are deployment concerns.
