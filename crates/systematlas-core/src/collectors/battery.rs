use crate::models::*;
use crate::providers::PlatformBatteryProvider;

pub struct StarshipBatteryProvider;

impl PlatformBatteryProvider for StarshipBatteryProvider {
    fn collect(&self) -> BatterySnapshotV1 {
        match collect_inner() {
            Ok(snapshot) => snapshot,
            Err(reason) => BatterySnapshotV1 {
                schema_version: SCHEMA_VERSION,
                collected_at: now_millis(),
                batteries: vec![],
                capability: CapabilityStatus::unsupported("battery", "Battery", reason),
            },
        }
    }
}

fn collect_inner() -> Result<BatterySnapshotV1, String> {
    let manager = starship_battery::Manager::new()
        .map_err(|e| format!("Battery manager unavailable: {e}"))?;
    let mut batteries = Vec::new();
    let iter = manager
        .batteries()
        .map_err(|e| format!("Battery enumeration failed: {e}"))?;
    for item in iter {
        let Ok(bat) = item else {
            continue;
        };
        let percent = (f32::from(bat.state_of_charge()) * 100.0).clamp(0.0, 100.0);
        let state = format!("{:?}", bat.state()).to_lowercase();
        let power_source = if state.contains("charging") || state.contains("full") {
            "ac".into()
        } else if state.contains("discharging") {
            "battery".into()
        } else {
            "unknown".into()
        };
        batteries.push(BatteryInfoV1 {
            vendor: Availability::from_option(
                bat.vendor().map(|s| s.to_string()),
                "Vendor unknown",
            ),
            model: Availability::from_option(bat.model().map(|s| s.to_string()), "Model unknown"),
            percent,
            state,
            health_percent: Availability::some(f32::from(bat.state_of_health()) * 100.0),
            cycle_count: Availability::from_option(bat.cycle_count(), "Cycle count unavailable"),
            voltage_v: Availability::some(
                bat.voltage()
                    .get::<starship_battery::units::electric_potential::volt>(),
            ),
            energy_rate_w: Availability::some(
                bat.energy_rate()
                    .get::<starship_battery::units::power::watt>(),
            ),
            time_to_empty_seconds: Availability::from_option(
                bat.time_to_empty()
                    .map(|t| t.get::<starship_battery::units::time::second>() as u64),
                "Time to empty unavailable",
            ),
            time_to_full_seconds: Availability::from_option(
                bat.time_to_full()
                    .map(|t| t.get::<starship_battery::units::time::second>() as u64),
                "Time to full unavailable",
            ),
            power_source,
        });
    }
    let capability = if batteries.is_empty() {
        CapabilityStatus::unsupported("battery", "Battery", "No battery detected")
    } else {
        CapabilityStatus::supported("battery", "Battery")
    };
    Ok(BatterySnapshotV1 {
        schema_version: SCHEMA_VERSION,
        collected_at: now_millis(),
        batteries,
        capability,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn battery_collect_never_panics() {
        let snapshot = StarshipBatteryProvider.collect();
        assert_eq!(snapshot.schema_version, SCHEMA_VERSION);
    }
}
