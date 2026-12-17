//! Numeric guest for the bundled cabinetmaker calculator.
//!
//! Inputs arrive as validated SI-adjacent values (millimetres and counts); all
//! geometry is calculated in integer micrometres so the results land on the
//! host's 0.001 mm resolution. The host supplies no imports and no state.

fn micros(mm: f64) -> i64 {
    (mm * 1000.0).round() as i64
}

fn mm(micrometres: i64) -> f64 {
    micrometres as f64 / 1000.0
}

/// `(span - first - last - (count - 1) * between) / count`.
///
/// A scratchpad calculation only: it does not infer overlay, hinge clearance
/// or manufacturing tolerances, and NaN means the entered gaps are impossible.
#[unsafe(no_mangle)]
pub extern "C" fn equal_inset_fronts(
    span_mm: f64,
    front_count: f64,
    first_gap_mm: f64,
    last_gap_mm: f64,
    between_gap_mm: f64,
) -> f64 {
    let count = front_count.round() as i64;
    if count < 1 {
        return f64::NAN;
    }
    let remaining =
        micros(span_mm) - micros(first_gap_mm) - micros(last_gap_mm) - (count - 1) * micros(between_gap_mm);
    if remaining <= 0 {
        return f64::NAN;
    }
    mm(remaining / count)
}

/// `(opening - count * thickness) / (count + 1)`, including top and bottom.
///
/// This is a clear-gap estimate, not a drilling or shelf-pin schedule.
#[unsafe(no_mangle)]
pub extern "C" fn equal_shelf_spacing(opening_mm: f64, shelf_count: f64, thickness_mm: f64) -> f64 {
    let count = shelf_count.round() as i64;
    if count < 1 {
        return f64::NAN;
    }
    let remaining = micros(opening_mm) - count * micros(thickness_mm);
    if remaining <= 0 {
        return f64::NAN;
    }
    mm(remaining / (count + 1))
}

/// `floor((usable stock + kerf) / (strip + kerf))` full strips.
///
/// One width only: no sheet nesting or cut-order claim. Enter usable stock
/// after any edge trim. Zero means no full strip fits.
#[unsafe(no_mangle)]
pub extern "C" fn straight_strip_yield(stock_mm: f64, strip_mm: f64, kerf_mm: f64) -> f64 {
    let usable = micros(stock_mm);
    let kerf = micros(kerf_mm);
    let per_strip = micros(strip_mm) + kerf;
    if per_strip <= 0 {
        return 0.0;
    }
    ((usable + kerf) / per_strip) as f64
}

/// Mirrors the input; the host converts the display unit.
#[unsafe(no_mangle)]
pub extern "C" fn convert_length(length_mm: f64) -> f64 {
    length_mm
}
