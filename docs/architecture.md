# Architecture

## Components

- `Technician` describes a worker's skill set and shift window.
- `WorkOrder` represents maintenance, lease, or inspection work against a property, including priority, release time, finish deadline, duration, prerequisites, and an optional exclusive resource.
- `schedule_work` validates the input graph and produces time-ordered `Assignment` and `DeferredWork` records.

The crate has no runtime dependencies. The CLI in `src/main.rs` is a small executable example; the scheduling API is exported by the library for integration into property-management systems.

## Planning flow

1. Validate non-empty unique work and technician identifiers, positive durations, valid deadline/shift windows, unique dependency edges, and dependency references.
2. Detect cyclic prerequisites using Kahn's topological algorithm.
3. Visit available work deterministically by priority, deadline, release time, then identifier. A dependent order is eligible only after all prerequisites have assignments.
4. Filter technicians by skill coverage and search each technician's earliest feasible shift slot. Existing reservations prevent overlapping work for the same technician or optional shared resource.
5. Emit assignments in start-time order and report work blocked by prerequisites, missing skills, or scheduling constraints.

Intervals are half-open and deadlines apply to completion. The first feasible slot is selected greedily; this is predictable and fast for operational queues, but does not promise a globally optimal plan.

## Validation

Unit tests exercise prerequisite ordering, resource exclusivity, skills, infeasible deadlines, missing dependencies, and cycles. CI runs formatting, Clippy with warnings denied, tests, and a build.
