//! Paddock: deterministic stewardship analysis for shared community spaces.
//!
//! The crate adapts rangeland grazing ideas (carrying capacity, rest periods,
//! trampling pressure, indicator species, and rotation) to civic commons such as
//! rooms, tools, garden beds, vehicles, and park zones. It is pure Rust library
//! code with no I/O or external services in the core engine.

use std::collections::{BTreeMap, HashMap};

/// Type of shared asset being stewarded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssetKind {
    /// A meeting room, kitchen, hall, or similar bookable space.
    Room,
    /// A loanable tool, kit, projector, vehicle, or equipment item.
    Equipment,
    /// A garden bed, lawn area, trail segment, or other outdoor zone.
    OutdoorZone,
    /// Any other community commons.
    Other,
}

/// Coarse season used for adaptive review and reporting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Season {
    /// Spring season.
    Spring,
    /// Summer season.
    Summer,
    /// Autumn / fall season.
    Fall,
    /// Winter season.
    Winter,
}

/// A sustainable-use warning band.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PressureBand {
    /// Less than 80% of carrying capacity.
    Healthy,
    /// At least 80% and below 100% of carrying capacity.
    Watch,
    /// At least 100% and below 125% of carrying capacity.
    OverCapacity,
    /// At least 125% of carrying capacity.
    Critical,
}

/// A shared community asset or zone, analogous to a rangeland paddock.
#[derive(Debug, Clone, PartialEq)]
pub struct Asset {
    /// Stable asset identifier used by events and observations.
    pub id: String,
    /// Human readable name.
    pub name: String,
    /// Asset category.
    pub kind: AssetKind,
    /// Sustainable pressure units per week before condition debt accumulates.
    pub weekly_recovery_capacity: f64,
    /// Required rest days after high-intensity use.
    pub required_rest_days: u32,
    /// Optional steward or owner responsible for care.
    pub steward: Option<String>,
    /// Substitute asset ids that can absorb comparable upcoming uses.
    pub equivalents: Vec<String>,
}

impl Asset {
    /// Construct an asset with capacity and rest assumptions.
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        kind: AssetKind,
        weekly_recovery_capacity: f64,
        required_rest_days: u32,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind,
            weekly_recovery_capacity,
            required_rest_days,
            steward: None,
            equivalents: Vec::new(),
        }
    }

    /// Attach a steward name.
    pub fn with_steward(mut self, steward: impl Into<String>) -> Self {
        self.steward = Some(steward.into());
        self
    }

    /// Declare equivalent substitute asset ids.
    pub fn with_equivalents(mut self, equivalents: Vec<impl Into<String>>) -> Self {
        self.equivalents = equivalents.into_iter().map(Into::into).collect();
        self
    }
}

/// A usage event such as a booking, borrowing, work party, or visit.
#[derive(Debug, Clone, PartialEq)]
pub struct UsageEvent {
    /// Stable event identifier.
    pub id: String,
    /// Referenced asset id.
    pub asset_id: String,
    /// Group or member using the asset.
    pub group: String,
    /// Day index in an arbitrary local planning timeline.
    pub day: i32,
    /// Duration in hours.
    pub duration_hours: f64,
    /// Number of participants or users.
    pub group_size: u32,
    /// Intensity from 0.0 (negligible) to values above 1.0 (very hard use).
    pub intensity: f64,
    /// Damage multiplier, e.g. muddy event, heavy loads, missing supplies.
    pub damage_factor: f64,
}

impl UsageEvent {
    /// Construct a usage event.
    pub fn new(
        id: impl Into<String>,
        asset_id: impl Into<String>,
        group: impl Into<String>,
        day: i32,
        duration_hours: f64,
        group_size: u32,
        intensity: f64,
    ) -> Self {
        Self {
            id: id.into(),
            asset_id: asset_id.into(),
            group: group.into(),
            day,
            duration_hours,
            group_size,
            intensity,
            damage_factor: 1.0,
        }
    }

    /// Attach a damage multiplier.
    pub fn with_damage_factor(mut self, damage_factor: f64) -> Self {
        self.damage_factor = damage_factor;
        self
    }

    /// Convert the event to pressure units.
    ///
    /// Formula: `intensity * duration * sqrt(group_size) * damage_factor`.
    /// Square-root group weighting keeps large groups meaningful without making
    /// every public meeting look catastrophic.
    pub fn pressure_units(&self) -> f64 {
        let users = (self.group_size.max(1) as f64).sqrt();
        self.intensity.max(0.0) * self.duration_hours.max(0.0) * users * self.damage_factor.max(0.0)
    }
}

/// Early-warning indicator category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IndicatorKind {
    /// Broken handles, damaged furniture, bare soil, or similar wear.
    Wear,
    /// Mess, contamination, or unresolved cleaning need.
    Mess,
    /// Complaint or conflict signal.
    Complaint,
    /// Late return, late departure, or schedule spillover.
    LateReturn,
    /// Missing supplies, parts, tools, or consumables.
    MissingSupplies,
    /// Positive recovery / rest quality observation.
    RestQuality,
}

/// A visible condition observation for an asset.
#[derive(Debug, Clone, PartialEq)]
pub struct ConditionObservation {
    /// Referenced asset id.
    pub asset_id: String,
    /// Day index in the same timeline as usage events.
    pub day: i32,
    /// Indicator category.
    pub kind: IndicatorKind,
    /// Severity from 0.0 to 1.0; RestQuality is interpreted as beneficial.
    pub severity: f64,
    /// Optional note for reports.
    pub note: String,
}

impl ConditionObservation {
    /// Construct a condition observation.
    pub fn new(
        asset_id: impl Into<String>,
        day: i32,
        kind: IndicatorKind,
        severity: f64,
        note: impl Into<String>,
    ) -> Self {
        Self {
            asset_id: asset_id.into(),
            day,
            kind,
            severity,
            note: note.into(),
        }
    }
}

/// User-configurable stewardship assumptions.
#[derive(Debug, Clone, PartialEq)]
pub struct StewardshipPlan {
    /// Minimum acceptable condition score in adaptive review.
    pub condition_floor: f64,
    /// Pressure units above which an event triggers required rest days.
    pub high_intensity_threshold: f64,
    /// Multiplier applied to nonlinear short-rest trampling penalties.
    pub trampling_weight: f64,
}

impl Default for StewardshipPlan {
    fn default() -> Self {
        Self {
            condition_floor: 0.70,
            high_intensity_threshold: 6.0,
            trampling_weight: 0.20,
        }
    }
}

/// Summary metrics for a single asset over an analysis window.
#[derive(Debug, Clone, PartialEq)]
pub struct AssetReport {
    /// Asset id.
    pub asset_id: String,
    /// Total pressure units from usage events.
    pub total_pressure: f64,
    /// Sustainable capacity for the window.
    pub sustainable_capacity: f64,
    /// Ratio of pressure to capacity.
    pub utilization_rate: f64,
    /// Warning band derived from utilization.
    pub band: PressureBand,
    /// Days of missing rest after last high-intensity use.
    pub rest_deficit_days: u32,
    /// Earliest suggested next usable day after required recovery.
    pub recovery_window_start_day: i32,
    /// Nonlinear penalty from repeated short-interval use.
    pub trampling_index: f64,
    /// Weighted early-warning score from observations.
    pub indicator_score: f64,
}

/// Fairness summary for usage distribution across groups.
#[derive(Debug, Clone, PartialEq)]
pub struct FairnessSummary {
    /// Share of total pressure by group, sorted by group name.
    pub group_pressure_share: BTreeMap<String, f64>,
    /// Largest share held by one group.
    pub max_share: f64,
    /// Herfindahl concentration index (0 dispersed, 1 monopolized).
    pub concentration_index: f64,
}

/// A recommended assignment for an upcoming event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RotationAssignment {
    /// Upcoming event id.
    pub event_id: String,
    /// Original requested asset id.
    pub requested_asset_id: String,
    /// Recommended asset id after greedy rotation.
    pub recommended_asset_id: String,
}

/// Classify a utilization rate into dashboard warning bands.
pub fn pressure_band(utilization_rate: f64) -> PressureBand {
    if utilization_rate >= 1.25 {
        PressureBand::Critical
    } else if utilization_rate >= 1.0 {
        PressureBand::OverCapacity
    } else if utilization_rate >= 0.80 {
        PressureBand::Watch
    } else {
        PressureBand::Healthy
    }
}

/// Compute total grazing pressure for an asset over all provided events.
pub fn grazing_pressure(asset_id: &str, events: &[UsageEvent]) -> f64 {
    events
        .iter()
        .filter(|e| e.asset_id == asset_id)
        .map(UsageEvent::pressure_units)
        .sum()
}

/// Compute rest deficit and next recovery day for one asset.
pub fn rest_deficit(
    asset: &Asset,
    events: &[UsageEvent],
    current_day: i32,
    plan: &StewardshipPlan,
) -> (u32, i32) {
    let last_high = events
        .iter()
        .filter(|e| e.asset_id == asset.id && e.pressure_units() >= plan.high_intensity_threshold)
        .map(|e| e.day)
        .max();
    match last_high {
        Some(day) => {
            let elapsed = (current_day - day).max(0) as u32;
            let deficit = asset.required_rest_days.saturating_sub(elapsed);
            (deficit, day + asset.required_rest_days as i32)
        }
        None => (0, current_day),
    }
}

/// Calculate a nonlinear trampling penalty for repeated uses before rest has elapsed.
pub fn trampling_index(asset: &Asset, events: &[UsageEvent], plan: &StewardshipPlan) -> f64 {
    let mut relevant: Vec<&UsageEvent> = events.iter().filter(|e| e.asset_id == asset.id).collect();
    relevant.sort_by_key(|e| e.day);
    let mut penalty = 0.0;
    for pair in relevant.windows(2) {
        let gap = (pair[1].day - pair[0].day).max(0) as f64;
        if gap < asset.required_rest_days as f64 {
            let missing = asset.required_rest_days as f64 - gap;
            penalty += (missing / asset.required_rest_days.max(1) as f64).powi(2)
                * pair[1].pressure_units()
                * plan.trampling_weight;
        }
    }
    penalty
}

/// Weighted early-warning score from condition observations.
pub fn indicator_score(asset_id: &str, observations: &[ConditionObservation]) -> f64 {
    observations
        .iter()
        .filter(|o| o.asset_id == asset_id)
        .map(|o| {
            let severity = o.severity.clamp(0.0, 1.0);
            match o.kind {
                IndicatorKind::Wear => 1.4 * severity,
                IndicatorKind::Mess => 0.8 * severity,
                IndicatorKind::Complaint => 1.2 * severity,
                IndicatorKind::LateReturn => 0.9 * severity,
                IndicatorKind::MissingSupplies => 1.1 * severity,
                IndicatorKind::RestQuality => -0.7 * severity,
            }
        })
        .sum::<f64>()
        .max(0.0)
}

/// Analyze one asset for a window length in days.
pub fn analyze_asset(
    asset: &Asset,
    events: &[UsageEvent],
    observations: &[ConditionObservation],
    current_day: i32,
    window_days: u32,
    plan: &StewardshipPlan,
) -> AssetReport {
    let pressure = grazing_pressure(&asset.id, events);
    let capacity = asset.weekly_recovery_capacity.max(0.0) * (window_days.max(1) as f64 / 7.0);
    let utilization = if capacity > 0.0 {
        pressure / capacity
    } else {
        f64::INFINITY
    };
    let (deficit, recovery_day) = rest_deficit(asset, events, current_day, plan);
    AssetReport {
        asset_id: asset.id.clone(),
        total_pressure: pressure,
        sustainable_capacity: capacity,
        utilization_rate: utilization,
        band: pressure_band(utilization),
        rest_deficit_days: deficit,
        recovery_window_start_day: recovery_day,
        trampling_index: trampling_index(asset, events, plan),
        indicator_score: indicator_score(&asset.id, observations),
    }
}

/// Produce reports for all assets.
pub fn analyze_range(
    assets: &[Asset],
    events: &[UsageEvent],
    observations: &[ConditionObservation],
    current_day: i32,
    window_days: u32,
    plan: &StewardshipPlan,
) -> Vec<AssetReport> {
    assets
        .iter()
        .map(|a| analyze_asset(a, events, observations, current_day, window_days, plan))
        .collect()
}

/// Compute fairness from pressure shares among groups.
pub fn fairness_summary(events: &[UsageEvent]) -> FairnessSummary {
    let mut pressure_by_group: BTreeMap<String, f64> = BTreeMap::new();
    for event in events {
        *pressure_by_group.entry(event.group.clone()).or_default() += event.pressure_units();
    }
    let total: f64 = pressure_by_group.values().sum();
    let mut max_share: f64 = 0.0;
    let mut concentration = 0.0;
    let group_pressure_share = pressure_by_group
        .into_iter()
        .map(|(g, p)| {
            let share = if total > 0.0 { p / total } else { 0.0 };
            max_share = max_share.max(share);
            concentration += share * share;
            (g, share)
        })
        .collect();
    FairnessSummary {
        group_pressure_share,
        max_share,
        concentration_index: concentration,
    }
}

/// Greedily assign upcoming events to requested or equivalent assets, minimizing projected pressure.
pub fn recommend_rotation(
    assets: &[Asset],
    history: &[UsageEvent],
    upcoming: &[UsageEvent],
) -> Vec<RotationAssignment> {
    let asset_by_id: HashMap<&str, &Asset> = assets.iter().map(|a| (a.id.as_str(), a)).collect();
    let mut projected: HashMap<String, f64> = assets
        .iter()
        .map(|a| (a.id.clone(), grazing_pressure(&a.id, history)))
        .collect();
    let mut assignments = Vec::new();

    for event in upcoming {
        let mut candidates = vec![event.asset_id.clone()];
        if let Some(asset) = asset_by_id.get(event.asset_id.as_str()) {
            candidates.extend(asset.equivalents.iter().cloned());
        }
        candidates.retain(|id| projected.contains_key(id));
        candidates.sort();
        candidates.dedup();
        let pressure = event.pressure_units();
        let chosen = candidates
            .into_iter()
            .min_by(|a, b| {
                let pa = projected.get(a).copied().unwrap_or(f64::INFINITY) + pressure;
                let pb = projected.get(b).copied().unwrap_or(f64::INFINITY) + pressure;
                pa.partial_cmp(&pb)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| a.cmp(b))
            })
            .unwrap_or_else(|| event.asset_id.clone());
        *projected.entry(chosen.clone()).or_default() += pressure;
        assignments.push(RotationAssignment {
            event_id: event.id.clone(),
            requested_asset_id: event.asset_id.clone(),
            recommended_asset_id: chosen,
        });
    }
    assignments
}

/// Estimate a sustainable weekly event cap for an event archetype.
pub fn sustainable_stocking_rate(asset: &Asset, typical_event: &UsageEvent) -> u32 {
    let per_event = typical_event.pressure_units();
    if per_event <= 0.0 {
        return u32::MAX;
    }
    (asset.weekly_recovery_capacity / per_event)
        .floor()
        .max(0.0) as u32
}

/// Adjust carrying capacity after a season based on observed condition.
/// Scores below the floor reduce capacity; resilient scores gently raise it.
pub fn adaptive_capacity_update(
    current_capacity: f64,
    condition_score: f64,
    plan: &StewardshipPlan,
) -> f64 {
    let score = condition_score.clamp(0.0, 1.0);
    let delta = if score < plan.condition_floor {
        -0.15 * (plan.condition_floor - score) / plan.condition_floor.max(0.01)
    } else {
        0.05 * (score - plan.condition_floor) / (1.0 - plan.condition_floor).max(0.01)
    };
    (current_capacity * (1.0 + delta)).max(0.0)
}

/// Render a compact plain-text stewardship report.
pub fn render_report(
    assets: &[Asset],
    reports: &[AssetReport],
    fairness: &FairnessSummary,
) -> String {
    let names: HashMap<&str, &str> = assets
        .iter()
        .map(|a| (a.id.as_str(), a.name.as_str()))
        .collect();
    let mut out = String::from("Paddock stewardship report\n");
    for report in reports {
        let name = names
            .get(report.asset_id.as_str())
            .copied()
            .unwrap_or(report.asset_id.as_str());
        out.push_str(&format!(
            "- {name}: {:.0}% capacity, {:?}, rest deficit {} days, indicator {:.2}\n",
            report.utilization_rate * 100.0,
            report.band,
            report.rest_deficit_days,
            report.indicator_score
        ));
    }
    out.push_str(&format!(
        "Fairness: largest group share {:.0}%, concentration {:.2}\n",
        fairness.max_share * 100.0,
        fairness.concentration_index
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room() -> Asset {
        Asset::new("room-a", "Community Room A", AssetKind::Room, 20.0, 3)
            .with_equivalents(vec!["room-b"])
    }
    fn plan() -> StewardshipPlan {
        StewardshipPlan::default()
    }

    #[test]
    fn pressure_units_use_sqrt_group_weight() {
        let e = UsageEvent::new("e1", "room-a", "choir", 1, 2.0, 9, 1.0).with_damage_factor(1.5);
        assert!((e.pressure_units() - 9.0).abs() < 1e-9);
    }

    #[test]
    fn grazing_pressure_sums_only_matching_asset() {
        let events = vec![
            UsageEvent::new("e1", "room-a", "a", 1, 2.0, 4, 1.0),
            UsageEvent::new("e2", "room-b", "b", 1, 10.0, 4, 1.0),
        ];
        assert!((grazing_pressure("room-a", &events) - 4.0).abs() < 1e-9);
    }

    #[test]
    fn pressure_bands_follow_thresholds() {
        assert_eq!(pressure_band(0.79), PressureBand::Healthy);
        assert_eq!(pressure_band(0.80), PressureBand::Watch);
        assert_eq!(pressure_band(1.0), PressureBand::OverCapacity);
        assert_eq!(pressure_band(1.25), PressureBand::Critical);
    }

    #[test]
    fn rest_deficit_counts_missing_days_after_high_use() {
        let asset = room();
        let events = vec![UsageEvent::new("e1", "room-a", "dance", 10, 3.0, 9, 1.0)];
        let (deficit, recovery) = rest_deficit(&asset, &events, 11, &plan());
        assert_eq!(deficit, 2);
        assert_eq!(recovery, 13);
    }

    #[test]
    fn rest_deficit_zero_without_high_use() {
        let asset = room();
        let events = vec![UsageEvent::new("e1", "room-a", "study", 10, 1.0, 1, 1.0)];
        assert_eq!(rest_deficit(&asset, &events, 11, &plan()).0, 0);
    }

    #[test]
    fn trampling_index_penalizes_short_gap() {
        let asset = room();
        let events = vec![
            UsageEvent::new("e1", "room-a", "a", 1, 3.0, 9, 1.0),
            UsageEvent::new("e2", "room-a", "b", 2, 3.0, 9, 1.0),
        ];
        assert!(trampling_index(&asset, &events, &plan()) > 0.0);
    }

    #[test]
    fn indicator_score_weights_and_offsets_rest_quality() {
        let obs = vec![
            ConditionObservation::new("room-a", 1, IndicatorKind::Complaint, 0.5, "noise"),
            ConditionObservation::new("room-a", 2, IndicatorKind::RestQuality, 0.5, "clean"),
        ];
        assert!((indicator_score("room-a", &obs) - 0.25).abs() < 1e-9);
    }

    #[test]
    fn analyze_asset_returns_critical_report() {
        let asset = room();
        let events = vec![UsageEvent::new("e1", "room-a", "festival", 1, 20.0, 9, 1.0)];
        let report = analyze_asset(&asset, &events, &[], 1, 7, &plan());
        assert_eq!(report.band, PressureBand::Critical);
        assert!(report.utilization_rate > 1.25);
    }

    #[test]
    fn fairness_summary_detects_concentration() {
        let events = vec![
            UsageEvent::new("e1", "room-a", "A", 1, 8.0, 1, 1.0),
            UsageEvent::new("e2", "room-a", "B", 1, 2.0, 1, 1.0),
        ];
        let f = fairness_summary(&events);
        assert!((f.group_pressure_share["A"] - 0.8).abs() < 1e-9);
        assert!(f.concentration_index > 0.6);
    }

    #[test]
    fn rotation_prefers_less_pressured_equivalent() {
        let assets = vec![
            room(),
            Asset::new("room-b", "Community Room B", AssetKind::Room, 20.0, 3),
        ];
        let history = vec![UsageEvent::new("old", "room-a", "A", 1, 10.0, 4, 1.0)];
        let upcoming = vec![UsageEvent::new("new", "room-a", "B", 2, 1.0, 1, 1.0)];
        let recs = recommend_rotation(&assets, &history, &upcoming);
        assert_eq!(recs[0].recommended_asset_id, "room-b");
    }

    #[test]
    fn sustainable_stocking_rate_floors_event_count() {
        let asset = room();
        let typical = UsageEvent::new("t", "room-a", "x", 1, 2.0, 4, 1.0);
        assert_eq!(sustainable_stocking_rate(&asset, &typical), 5);
    }

    #[test]
    fn adaptive_update_reduces_capacity_when_condition_falls() {
        let updated = adaptive_capacity_update(100.0, 0.35, &plan());
        assert!(updated < 100.0);
    }

    #[test]
    fn render_report_contains_asset_and_fairness() {
        let asset = room();
        let report = analyze_asset(&asset, &[], &[], 0, 7, &plan());
        let text = render_report(&[asset], &[report], &fairness_summary(&[]));
        assert!(text.contains("Community Room A"));
        assert!(text.contains("Fairness"));
    }
}
