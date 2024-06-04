use question_mark::*;

fn main() {
    let a = One {
        first_layer : Some(Two {
            second_layer: Some(Three {
                third_layer: Some(Four {
                    fourth_layer: Some(0b110)
                })
            })
        })
    };
    let b = One {
        first_layer : Some(Two {
            second_layer: Some(Three {
                third_layer: Some(Four {
                    fourth_layer: None
                })
            })
        })
    };
    // output: 6
    println!("{:?}", match a.get_fourth_layer() {
        Some(e) => e,
        None => 0
    });
    //output: 110
    println!("{:?}", match b.get_fourth_layer() {
        Some(e) => e,
        None => 110
    })
}