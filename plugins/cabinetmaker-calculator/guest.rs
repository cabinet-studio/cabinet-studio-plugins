//! Numeric guest for the bundled cabinetmaker calculator.
//!
//! Inputs arrive as validated SI-adjacent values (millimetres, counts and whole
//! day numbers); geometry is calculated in integer micrometres so the results
//! land on the host's 0.001 mm resolution. The host supplies no imports and no
//! state.

fn micros(mm: f64) -> i64 {
    (mm * 1000.0).round() as i64
}

fn mm(micrometres: i64) -> f64 {
    micrometres as f64 / 1000.0
}

/// Six-decimal cleanup for ratios that would otherwise show f64 noise.
fn tidy(value: f64) -> f64 {
    let rounded = (value * 1e6).round() / 1e6;
    if rounded == 0.0 { 0.0 } else { rounded }
}

/// Millimetre result at the host's 0.001 mm resolution.
fn round_mm(mm: f64) -> f64 {
    (mm * 1000.0).round() / 1000.0
}

/// The factor a choice ordinal selects, or `None` when the ordinal is out of range.
fn unit(ordinal: f64, factors: &[f64]) -> Option<f64> {
    let index = ordinal.round();
    if index < 0.0 || index >= factors.len() as f64 {
        return None;
    }
    Some(factors[index as usize])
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

/// Percentages. Mode ordinal: 0 `percent` % of `value`, 1 `value` is `percent` % of the
/// result, 2 `value` plus `percent` %, 3 `value` minus `percent` %, 4 change from `percent`
/// to `value` as a %. A zero divisor means the entered values are impossible.
#[unsafe(no_mangle)]
pub extern "C" fn percentage(mode: f64, percent: f64, value: f64) -> f64 {
    let result = match mode.round() as i64 {
        0 => value * percent / 100.0,
        1 if percent != 0.0 => value * 100.0 / percent,
        2 => value * (1.0 + percent / 100.0),
        3 => value * (1.0 - percent / 100.0),
        4 if percent != 0.0 => (value - percent) / percent * 100.0,
        _ => f64::NAN,
    };
    tidy(result)
}

/// `base * factor * (1 + percent / 100)` at 0.001 mm resolution.
#[unsafe(no_mangle)]
pub extern "C" fn scale_with_percent(base_mm: f64, factor: f64, percent: f64) -> f64 {
    round_mm(base_mm * factor * (1.0 + percent / 100.0))
}

/// Millimetres per unit, in the manifest's show-as order: mm, cm, m, in, ft.
const LENGTH_UNITS: [f64; 5] = [1.0, 10.0, 1000.0, 25.4, 304.8];

/// Millilitres per unit, in the manifest's order: ml, l, tsp, tbsp, cup, fl oz (US customary).
const VOLUME_UNITS: [f64; 6] =
    [1.0, 1000.0, 4.928_921_593_75, 14.786_764_781_25, 236.588_236_5, 29.573_529_562_5];

/// Grams per unit, in the manifest's order: g, kg, oz, lb.
const MASS_UNITS: [f64; 4] = [1.0, 1000.0, 28.349_523_125, 453.592_37];

/// A length entered in the app's unit, shown in the chosen unit.
#[unsafe(no_mangle)]
pub extern "C" fn convert_length_units(length_mm: f64, show_as: f64) -> f64 {
    match unit(show_as, &LENGTH_UNITS) {
        Some(factor) => tidy(length_mm / factor),
        None => f64::NAN,
    }
}

/// Converts a volume between the manifest's units.
#[unsafe(no_mangle)]
pub extern "C" fn convert_volume(value: f64, from_unit: f64, to_unit: f64) -> f64 {
    match (unit(from_unit, &VOLUME_UNITS), unit(to_unit, &VOLUME_UNITS)) {
        (Some(from), Some(to)) => tidy(value * from / to),
        _ => f64::NAN,
    }
}

/// Converts a mass between the manifest's units.
#[unsafe(no_mangle)]
pub extern "C" fn convert_mass(value: f64, from_unit: f64, to_unit: f64) -> f64 {
    match (unit(from_unit, &MASS_UNITS), unit(to_unit, &MASS_UNITS)) {
        (Some(from), Some(to)) => tidy(value * from / to),
        _ => f64::NAN,
    }
}

/// Adds whole days to a date; a date is a whole day count since 1970-01-01.
#[unsafe(no_mangle)]
pub extern "C" fn date_shift(start_date: f64, days: f64) -> f64 {
    if days.fract() != 0.0 {
        return f64::NAN;
    }
    start_date.round() + days.round()
}

/// Whole days from one date to another; negative when the second date is earlier.
#[unsafe(no_mangle)]
pub extern "C" fn date_span(from_date: f64, to_date: f64) -> f64 {
    to_date.round() - from_date.round()
}

/// Diagonal of a rectangular panel: the squaring check.
#[unsafe(no_mangle)]
pub extern "C" fn panel_diagonal(width_mm: f64, height_mm: f64) -> f64 {
    round_mm((width_mm * width_mm + height_mm * height_mm).sqrt())
}

/// Banding length around a rectangular panel.
#[unsafe(no_mangle)]
pub extern "C" fn edge_banding_perimeter(width_mm: f64, height_mm: f64) -> f64 {
    round_mm(2.0 * (width_mm + height_mm))
}

/// Panel area in square metres.
#[unsafe(no_mangle)]
pub extern "C" fn panel_area(width_mm: f64, height_mm: f64) -> f64 {
    tidy(width_mm / 1000.0 * (height_mm / 1000.0))
}

/// A front with a full overlay on both sides of the opening.
#[unsafe(no_mangle)]
pub extern "C" fn overlay_front_size(opening_mm: f64, overlay_mm: f64) -> f64 {
    round_mm(opening_mm + 2.0 * overlay_mm)
}

/// Material cost from a running length and a price per metre.
#[unsafe(no_mangle)]
pub extern "C" fn material_cost(length_mm: f64, price_per_metre: f64) -> f64 {
    tidy(length_mm / 1000.0 * price_per_metre)
}
