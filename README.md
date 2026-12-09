# ECO Real Estate Workload Scheduler

A deterministic Rust scheduling library and CLI for property maintenance, inspections, and lease operations. It assigns work to qualified technicians or leasing agents while respecting work windows, deadlines, dependencies, shifts, and shared equipment.

## Scheduling model

Times are unsigned integer minutes on a caller-defined planning horizon. A work order's deadline is its latest permitted **finish** time. Assignments use half-open intervals `[start, end)`, so one job can begin exactly when another finishes.

The scheduler:

- Orders ready work by descending priority, then earliest deadline, availability, and identifier.
- Requires all prerequisite work orders to finish before dependent work can begin; rejects missing dependencies and cycles.
- Assigns only technicians whose skills include every required skill.
- Respects technician shifts, job release times, completion deadlines, exclusive technician time, and optional shared-resource reservations.
- Returns unscheduled work with a reason when it has no qualified technician, no feasible slot, or a deferred prerequisite.

This is a deterministic greedy planner, not an optimal global solver. The caller owns persistence, time-zone conversion, and the mapping of real property assets to resource identifiers.

## Run

```powershell
cargo run
```

The example schedules an HVAC inspection followed by lease-renewal work for the same property.

## Validate

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --all-targets
```

## Documentation

- [Architecture and scheduling behavior](docs/architecture.md)
- [Project page](docs/index.html)

## GitHub Pages

The static project page is published from `main` under `/docs`. The deployment workflow is also available for repositories with GitHub Actions runners enabled.
