//! Analysis names and progress text for the run controls, settings and loader.

use xsim_project::AnalysisChoice;

/// Every analysis the Run button can execute, in menu order.
pub const ANALYSES: [AnalysisChoice; 4] = [
    AnalysisChoice::OperatingPoint,
    AnalysisChoice::DcSweep,
    AnalysisChoice::Ac,
    AnalysisChoice::Transient,
];

/// `"Transient"`, `"AC sweep"`, ...
pub fn analysis_label(choice: AnalysisChoice) -> &'static str {
    match choice {
        AnalysisChoice::OperatingPoint => "Operating point",
        AnalysisChoice::DcSweep => "DC sweep",
        AnalysisChoice::Ac => "AC sweep",
        AnalysisChoice::Transient => "Transient",
    }
}

/// `"42%"` for a progress fraction.
pub fn format_percent(fraction: f64) -> String {
    format!("{:.0}%", (fraction.clamp(0.0, 1.0) * 100.0).floor())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_rounds_down() {
        assert_eq!(format_percent(0.4299), "42%");
        assert_eq!(format_percent(1.5), "100%");
        assert_eq!(format_percent(-1.0), "0%");
    }
}
