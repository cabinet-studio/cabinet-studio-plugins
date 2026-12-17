//! Numeric guest for the bundled tool assembly calculator.
//!
//! Inputs arrive as validated millimetres and a measurement-kind ordinal;
//! all dimensions are calculated in integer micrometres so the results land
//! on the host's 0.001 mm resolution. The host supplies no imports and no
//! state. Dimensions only: nothing here verifies a safe installation.
//!
//! One export per component: a multi-value `(f64, f64, f64)` return is
//! emitted as an sret pointer under `extern "C"`, which the host's
//! signature check rejects, so the three components ship as three tools
//! over the same inputs.

fn micros(mm: f64) -> i64 {
    (mm * 1000.0).round() as i64
}

fn mm(micrometres: i64) -> f64 {
    micrometres as f64 / 1000.0
}

/// `(stickout, gauge_length, insertion_length)` in micrometres for overall
/// length `l`, gauge-to-holder-mouth `h`, and one measurement whose kind is
/// 0 = insertion length, 1 = stickout, 2 = gauge length. `None` means the
/// entered combination is impossible.
fn assembly(overall_mm: f64, holder_mm: f64, kind: f64, measurement_mm: f64) -> Option<(i64, i64, i64)> {
    let (l, h, meas) = (micros(overall_mm), micros(holder_mm), micros(measurement_mm));
    let s = match kind.round() as i64 {
        0 => l - meas,
        1 => meas,
        2 => meas - h,
        _ => return None,
    };
    if l <= 0 || h < 0 || s <= 0 {
        return None;
    }
    let i = l - s;
    if i <= 0 {
        return None;
    }
    Some((s, h + s, i))
}

fn component(overall_mm: f64, holder_mm: f64, kind: f64, measurement_mm: f64, index: usize) -> f64 {
    match assembly(overall_mm, holder_mm, kind, measurement_mm) {
        Some(values) => mm([values.0, values.1, values.2][index]),
        None => f64::NAN,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn tool_assembly_stickout(
    overall_mm: f64,
    holder_mm: f64,
    kind: f64,
    measurement_mm: f64,
) -> f64 {
    component(overall_mm, holder_mm, kind, measurement_mm, 0)
}

#[unsafe(no_mangle)]
pub extern "C" fn tool_assembly_gauge(
    overall_mm: f64,
    holder_mm: f64,
    kind: f64,
    measurement_mm: f64,
) -> f64 {
    component(overall_mm, holder_mm, kind, measurement_mm, 1)
}

#[unsafe(no_mangle)]
pub extern "C" fn tool_assembly_insertion(
    overall_mm: f64,
    holder_mm: f64,
    kind: f64,
    measurement_mm: f64,
) -> f64 {
    component(overall_mm, holder_mm, kind, measurement_mm, 2)
}

/// Stickout over cutting diameter.
#[unsafe(no_mangle)]
pub extern "C" fn stickout_ratio(stickout_mm: f64, diameter_mm: f64) -> f64 {
    let d = micros(diameter_mm);
    if d <= 0 {
        return f64::NAN;
    }
    micros(stickout_mm) as f64 / d as f64
}
