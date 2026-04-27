use clap::Parser;

#[derive(Parser)]
#[command(name = "paddock")]
#[command(about = "Rangeland grazing science for shared community space stewardship")]
struct Cli {
    /// Print the built-in demo stewardship report
    #[arg(long)]
    demo: bool,
}

fn main() {
    let _cli = Cli::parse();

    let room_a = paddock::Asset::new(
        "room-a",
        "Community Room A",
        paddock::AssetKind::Room,
        20.0,
        3,
    )
    .with_steward("Maya")
    .with_equivalents(vec!["room-b"]);
    let room_b = paddock::Asset::new(
        "room-b",
        "Community Room B",
        paddock::AssetKind::Room,
        20.0,
        3,
    );
    let assets = vec![room_a, room_b];
    let events = vec![
        paddock::UsageEvent::new("booking-1", "room-a", "choir", 1, 3.0, 16, 1.0),
        paddock::UsageEvent::new("booking-2", "room-a", "dance", 2, 4.0, 9, 1.2),
        paddock::UsageEvent::new("booking-3", "room-b", "study", 3, 2.0, 4, 0.6),
    ];
    let observations = vec![paddock::ConditionObservation::new(
        "room-a",
        3,
        paddock::IndicatorKind::Complaint,
        0.5,
        "noise and messy floor",
    )];
    let plan = paddock::StewardshipPlan::default();
    let reports = paddock::analyze_range(&assets, &events, &observations, 3, 7, &plan);
    let fairness = paddock::fairness_summary(&events);
    print!("{}", paddock::render_report(&assets, &reports, &fairness));
}
