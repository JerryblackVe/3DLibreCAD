// SPDX-License-Identifier: MPL-2.0
//! Experimental native bridge; not the public geometry SDK.

#![deny(unsafe_op_in_unsafe_fn)]

use std::sync::Mutex;

static OCCT_LOCK: Mutex<()> = Mutex::new(());

extern "C" {
    fn librecad3d_box_volume(x: f64, y: f64, z: f64, volume: *mut f64) -> i32;
    fn librecad3d_box_triangles(x: f64, y: f64, z: f64, xyz: *mut f64, capacity: i32) -> i32;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeometryError {
    InvalidDimensions,
    InvalidShape,
    NativeFailure,
}

fn valid_dimensions(x: f64, y: f64, z: f64) -> bool {
    [x, y, z]
        .into_iter()
        .all(|value| value.is_finite() && (0.001..=10_000.0).contains(&value))
}

/// Builds and checks an exact OCCT solid, then measures its volume in mm³.
/// Dimensions are in mm, within 0.001..=10_000. This is a bounded phase-0 probe.
/// No native shape handle or reference survives the call.
pub fn box_volume_mm3(x: f64, y: f64, z: f64) -> Result<f64, GeometryError> {
    if !valid_dimensions(x, y, z) {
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

/// Three XYZ vertices in millimetres, with outward winding for this box probe.
pub type Triangle = [[f64; 3]; 3];

/// Temporary visualization mesh, not a persistent shape or public SDK contract.
/// The exact B-rep is created and validated by OCCT before triangulation.
pub fn box_triangles_mm(x: f64, y: f64, z: f64) -> Result<[Triangle; 12], GeometryError> {
    if !valid_dimensions(x, y, z) {
        return Err(GeometryError::InvalidDimensions);
    }
    let _guard = OCCT_LOCK.lock().map_err(|_| GeometryError::NativeFailure)?;
    let mut triangles = [[[0.0_f64; 3]; 3]; 12];
    // SAFETY: nested arrays are contiguous and contain 108 doubles.
    // The native bridge checks capacity and writes only within this array,
    // never retains its pointer and catches C++ exceptions.
    let status =
        unsafe { librecad3d_box_triangles(x, y, z, triangles.as_mut_ptr().cast::<f64>(), 108) };
    match status {
        0 if triangles.iter().flatten().flatten().all(|v| v.is_finite()) => Ok(triangles),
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

    fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
        [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
    }

    fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }

    fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    fn verify_mesh(x: f64, y: f64, z: f64) {
        let triangles = box_triangles_mm(x, y, z).unwrap();
        let dimensions = [x, y, z];
        let center = [x / 2.0, y / 2.0, z / 2.0];
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        let mut area = 0.0;
        let mut signed_volume = 0.0;
        for [a, b, c] in triangles {
            let normal = cross(sub(b, a), sub(c, a));
            assert!(dot(normal, sub(a, center)) > 0.0);
            area += dot(normal, normal).sqrt() / 2.0;
            signed_volume += dot(a, cross(b, c)) / 6.0;
            for point in [a, b, c] {
                for axis in 0..3 {
                    min[axis] = min[axis].min(point[axis]);
                    max[axis] = max[axis].max(point[axis]);
                }
            }
        }
        for axis in 0..3 {
            assert!(min[axis].abs() < 1e-9);
            assert!((max[axis] - dimensions[axis]).abs() < 1e-9);
        }
        assert!((area - 2.0 * (x * y + x * z + y * z)).abs() < 1e-6);
        let exact_volume = box_volume_mm3(x, y, z).unwrap();
        assert!((signed_volume - exact_volume).abs() < 1e-6);
        println!(
            "OCCT mesh: 12 triangles, area={area} mm^2, signed volume={signed_volume} mm^3"
        );
    }

    #[test]
    fn box_mesh_bounds_winding_area_and_volume() {
        verify_mesh(20.0, 30.0, 40.0);
    }

    #[test]
    fn changed_box_mesh_matches_exact_geometry() {
        verify_mesh(25.0, 30.0, 40.0);
    }

    #[test]
    fn mesh_rejects_invalid_dimensions() {
        for value in [0.0, -1.0, f64::NAN, f64::INFINITY, 10_001.0] {
            assert_eq!(
                box_triangles_mm(value, 30.0, 40.0),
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
