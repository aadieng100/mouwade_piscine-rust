#[derive(Debug , PartialEq)]

pub struct Circle {
    pub center: Point,
    pub radius: f64,
}

impl Circle {
    pub fn new(x: f64, y: f64, radius: f64) -> Self {
        self::Circle {
            center: Point { x: x, y: y },
            radius: radius,
        }
    }

    pub fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius.powi(2)
    }

    pub fn diameter(&self) -> f64 {
        self.radius * 2.0
    }

    pub fn intersect(&self, second_circle: &Circle) -> bool {
        let d: f64 = self.center.distance(&second_circle.center);
        let r1: f64 = self.radius;
        let r2: f64 = second_circle.radius;
        let mut result_intersect = false;
        if (d == r1 + r2)
            || (d == 0.0 && r1 == r2)
            || (d == r1 - r2)
            || (d == r2 - r1)
            || (d < r1 + r2)
        {
            result_intersect = true;
        }
        result_intersect
    }
}

#[derive(Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn distance(&self, second_circle: &Point) -> f64 {
        let distance: f64 =
            ((self.x - second_circle.x).powi(2) + (self.y - second_circle.y).powi(2)).sqrt();
        distance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let circle = Circle::new(500.0, 500.0, 150.0);
        let circle1 = Circle {
            center: Point { x: 80.0, y: 115.0 },
            radius: 30.0,
        };
        let point_a = Point { x: 1.0, y: 1.0 };
        let point_b = Point { x: 0.0, y: 0.0 };
        assert_eq!(circle, Circle { center: Point { x: 500.0, y: 500.0 }, radius: 150.0 });
        assert_eq!(circle.area(),70685.83470577035);
        assert_eq!(circle.diameter(),300.0);
        assert_eq!(circle.intersect(&circle1),false);
        assert_eq!(point_a.distance(&point_b),1.4142135623730951);
    }
}
