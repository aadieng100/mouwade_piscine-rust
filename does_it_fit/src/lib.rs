pub mod areas_volumes;
pub use crate::areas_volumes::*;

pub fn area_fit(
    x: usize,
    y: usize,
    objects: areas_volumes::GeometricalShapes,
    times: usize,
    a: usize,
    b: usize
) -> bool {
    use GeometricalShapes::*;
    let area: usize = match objects {
        Circle => circle_area(a) as usize,
        Rectangle => rectangle_area(a, b),
        Square => square_area(a),
        Triangle => triangle_area(a, b) as usize,
    };
    area * times < x * y
}

pub fn volume_fit(
    x: usize,
    y: usize,
    z: usize,
    objects: areas_volumes::GeometricalVolumes,
    times: usize,
    a: usize,
    b: usize,
    c: usize
) -> bool {
    use GeometricalVolumes::*;
    let volume = match objects {
        Cube => cube_volume(a),
        Sphere => sphere_volume(a) as usize,
        Cone => cone_volume(a, b) as usize,
        Pyramid => triangular_pyramid_volume(triangle_area(a, b), c) as usize,
        Parallelepiped => parallelepiped_volume(a, b, c) as usize,
    };
    parallelepiped_volume(x, y, z) > volume * times
}
