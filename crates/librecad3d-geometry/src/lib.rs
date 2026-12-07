// SPDX-License-Identifier: MPL-2.0
//! Experimental native bridge; not the public geometry SDK.

#![deny(unsafe_op_in_unsafe_fn)]

use std::sync::Mutex;

static OCCT_LOCK: Mutex<()> = Mutex::new(());

extern "C" {
    fn librecad3d_box_volume(x: f64, y: f64, z: f64, volume: *mut f64) -> i32;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeometryError {
    InvalidDimensions,
    InvalidShape,
    NativeFailure,
}

/// Builds and checks an exact OCCT solid, then measures its volume in mm³.
/// Dimensions are in mm, within 0.001..=10_000. This is a bounded phase-0 probe.
/// No native shape handle or reference survives the call.
pub fn box_volume_mm3(x: f64, y: f64, z: f64) -> Result<f64, GeometryError> {
    if [x, y, z]
        .into_iter()
        .any(|value| !value.is_finite() || !(0.001..=10_000.0).contains(&value))
    {
        return Err(GeometryError::InvalidDimensions);
    }
    let _guard = OCCT_LOCK.lock().map_err(|_| GeometryError::NativeFailure)?;
    let mut volume = 0.0;
    // SAFETY: the C ABI takes three doubles and writes at most one double
    // to a valid exclusive pointer during the call. The native wrapper
    // catches C++ exceptions and never retains this pointer. Calls serialize.
    let status = unsafe { librecad3d_box_volume(x, y, z, &mut volume) };
    match status {
        0 if volume.is_finite() && volume > 0.0 => Ok(volume),
        1 => Err(GeometryError::InvalidDimensions),
        2 => Err(GeometryError::InvalidShape),
        _ => Err(GeometryError::NativeFailure),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn verify(x: f64, y: f64, z: f64, expected: f64) {
        let actual = box_volume_mm3(x, y, z).unwrap();
        println!("OCCT B-rep validated: {x} x {y} x {z} mm, volume={actual} mm^3");
        assert!((actual - expected).abs() <= 1e-6, "volume={actual}");
    }

    #[test]
    fn reference_box() {
        verify(20.0, 30.0, 40.0, 24_000.0);
    }

    #[test]
    fn changed_dimension() {
        verify(25.0, 30.0, 40.0, 30_000.0);
    }

    #[test]
    fn rejects_invalid_dimensions() {
        for value in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(
                box_volume_mm3(value, 30.0, 40.0),
                Err(GeometryError::InvalidDimensions)
            );
        }
    }

    #[test]
    fn rejects_outside_probe_limits() {
        for value in [0.0001, 10_001.0] {
            assert_eq!(
                box_volume_mm3(20.0, value, 40.0),
                Err(GeometryError::InvalidDimensions)
            );
        }
    }

    #[test]
    fn concurrent_calls_are_independent() {
        let a = std::thread::spawn(|| verify(20.0, 30.0, 40.0, 24_000.0));
        let b = std::thread::spawn(|| verify(25.0, 30.0, 40.0, 30_000.0));
        a.join().unwrap();
        b.join().unwrap();
    }
}
