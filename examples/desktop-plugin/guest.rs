//! Example numeric guest: edge banding allowance.
//! Built independently of Cabinet Studio and installed as a local package.

fn micros(mm: f64) -> i64 {
    (mm * 1000.0).round() as i64
}

/// Total banding length in millimetres; NaN reports that the result is beyond
/// the host's accepted length range.
#[unsafe(no_mangle)]
pub extern "C" fn edge_banding(edge_mm: f64, edge_count: f64, allowance_mm: f64) -> f64 {
    let count = edge_count.round() as i64;
    if count < 1 {
        return f64::NAN;
    }
    let total = count * (micros(edge_mm) + micros(allowance_mm));
    if total > 1_000_000_000 {
        return f64::NAN;
    }
    total as f64 / 1000.0
}
