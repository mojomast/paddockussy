# Paddock

Paddock is a Rust library for stewardship analysis of shared community spaces and assets. It adapts rangeland grazing science concepts—carrying capacity, stocking rate, rest periods, trampling pressure, indicator species, and rotational grazing—to civic commons such as meeting rooms, tools, garden beds, park zones, vehicles, and event kits.

The crate is intentionally local-first and deterministic: no network calls, no machine learning, and no external services are required for the core analysis.

## Implemented instruments

- Domain models for assets/paddocks, usage events, condition observations, seasons, and stewardship plans.
- Grazing pressure and sustainable stocking-rate scoring.
- Rest deficit, recovery window, and trampling-index calculations.
- Greedy rotation recommendations across equivalent assets.
- Indicator-condition monitoring, fairness summaries, and plain-text report rendering.

## Install / build

```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --release
```

Optional local install of the demo CLI:

```bash
cargo install --path .
```

## Library usage

```rust
use paddock::{
    analyze_range, fairness_summary, render_report, Asset, AssetKind,
    ConditionObservation, IndicatorKind, StewardshipPlan, UsageEvent,
};

let assets = vec![
    Asset::new("room-a", "Community Room A", AssetKind::Room, 20.0, 3)
        .with_equivalents(vec!["room-b"]),
    Asset::new("room-b", "Community Room B", AssetKind::Room, 20.0, 3),
];

let events = vec![
    UsageEvent::new("booking-1", "room-a", "choir", 1, 3.0, 16, 1.0),
    UsageEvent::new("booking-2", "room-a", "dance", 2, 4.0, 9, 1.2),
];

let observations = vec![ConditionObservation::new(
    "room-a",
    3,
    IndicatorKind::Complaint,
    0.5,
    "mess after event",
)];

let plan = StewardshipPlan::default();
let reports = analyze_range(&assets, &events, &observations, 3, 7, &plan);
let fairness = fairness_summary(&events);
let text = render_report(&assets, &reports, &fairness);
println!("{text}");
```

## Demo CLI

The binary is a thin demo wrapper around the library:

```bash
cargo run -- --demo
```

## Test

```bash
export PATH="$HOME/.cargo/bin:$PATH"
cargo fmt
cargo test
cargo build --release
```
