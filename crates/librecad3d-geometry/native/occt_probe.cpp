// SPDX-License-Identifier: MPL-2.0
// Uses Open CASCADE Technology (LGPL-2.1 with OCCT exception).
#include <BRepCheck_Analyzer.hxx>
#include <BRepGProp.hxx>
#include <BRepPrimAPI_MakeBox.hxx>
#include <BRepMesh_IncrementalMesh.hxx>
#include <BRep_Tool.hxx>
#include <Poly_Triangulation.hxx>
#include <TopExp_Explorer.hxx>
#include <TopLoc_Location.hxx>
#include <TopoDS.hxx>
#include <TopoDS_Face.hxx>
#include <gp_Pnt.hxx>
#include <utility>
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

// Box-only bounded viewport probe. The buffer contains 12 triangles,
// each with three XYZ vertices in millimetres. No native object escapes.
extern "C" int librecad3d_box_triangles(double x, double y, double z,
                                       double* xyz, int capacity) noexcept {
    constexpr int required = 12 * 3 * 3;
    if (xyz == nullptr || capacity != required || !valid_dimension(x) ||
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
        BRepMesh_IncrementalMesh mesher(solid, 0.01, Standard_False,
                                        0.5, Standard_False);
        if (!mesher.IsDone()) {
            return 2;
        }
        int offset = 0;
        for (TopExp_Explorer explorer(solid, TopAbs_FACE); explorer.More();
             explorer.Next()) {
            const TopoDS_Face face = TopoDS::Face(explorer.Current());
            TopLoc_Location location;
            const Handle(Poly_Triangulation)& mesh =
                BRep_Tool::Triangulation(face, location);
            if (mesh.IsNull() || mesh->NbTriangles() <= 0) {
                return 2;
            }
            for (int i = 1; i <= mesh->NbTriangles(); ++i) {
                if (offset > required - 9) {
                    return 2;
                }
                int a, b, c;
                mesh->Triangle(i).Get(a, b, c);
                if (face.Orientation() == TopAbs_REVERSED) {
                    std::swap(b, c);
                }
                for (int index : {a, b, c}) {
                    if (index < 1 || index > mesh->NbNodes()) {
                        return 2;
                    }
                    const gp_Pnt p =
                        mesh->Node(index).Transformed(location.Transformation());
                    if (!std::isfinite(p.X()) || !std::isfinite(p.Y()) ||
                        !std::isfinite(p.Z())) {
                        return 2;
                    }
                    xyz[offset++] = p.X();
                    xyz[offset++] = p.Y();
                    xyz[offset++] = p.Z();
                }
            }
        }
        return offset == required ? 0 : 2;
    } catch (...) {
        return 3;
    }
}
