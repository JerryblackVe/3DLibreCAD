// SPDX-License-Identifier: MPL-2.0
// Uses Open CASCADE Technology (LGPL-2.1 with OCCT exception).
#include <BRepCheck_Analyzer.hxx>
#include <BRepGProp.hxx>
#include <BRepPrimAPI_MakeBox.hxx>
#include <GProp_GProps.hxx>
#include <TopoDS_Solid.hxx>
#include <cmath>

namespace {
bool valid_dimension(double value) noexcept {
    return std::isfinite(value) && value >= 0.001 && value <= 10000.0;
}
}

// Only a numerical result crosses the C ABI; OCCT objects stay in this call.
// Status: 0 success, 1 invalid input, 2 invalid B-rep, 3 native failure.
extern "C" int librecad3d_box_volume(double x, double y, double z,
                                    double* volume) noexcept {
    if (volume == nullptr || !valid_dimension(x) ||
        !valid_dimension(y) || !valid_dimension(z)) {
        return 1;
    }
    try {
        BRepPrimAPI_MakeBox builder(x, y, z);
        const TopoDS_Solid solid = builder.Solid();
        if (!builder.IsDone() || solid.IsNull() ||
            !BRepCheck_Analyzer(solid, Standard_True).IsValid()) {
            return 2;
        }
        GProp_GProps properties;
        BRepGProp::VolumeProperties(solid, properties, Standard_True,
                                    Standard_False, Standard_False);
        const double result = properties.Mass();
        if (!std::isfinite(result) || result <= 0.0) {
            return 2;
        }
        *volume = result;
        return 0;
    } catch (...) {
        return 3;
    }
}
