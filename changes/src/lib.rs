#[derive(Debug, Eq, PartialEq, Clone)]
pub struct Light {
    pub alias: String,
    pub brightness: u8,
}

impl Light {
    pub fn new(alias: &str) -> Self {
        self::Light {
            alias: alias.to_string(),
            brightness: 0,
        }
    }
}

pub fn change_brightness(lights: &mut Vec<Light>, alias: &str, value: u8) {
    for light in lights {
        if light.alias == alias {
            light.brightness=value;
            break;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let mut lights = vec![
            Light::new("bedroom"),
        ];
        change_brightness(&mut lights,"bedroom",240);
        assert_eq!(lights, vec![Light { alias: "bedroom".to_string(), brightness: 240 }]);
    }
}
