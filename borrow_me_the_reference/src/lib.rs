pub fn delete_and_backspace(s: &mut String) {
    let mut tab_s = Vec::new();
    let mut count: isize = 0;
    for i in s.chars() {
        if i == '-' {
            tab_s.pop();
        } else if i == '+' {
            tab_s.push(i.to_string());
            tab_s.pop();
            count += 1;
        } else {
            tab_s.push(i.to_string());
            if count > 0 {
                for _i in 0..1 {
                    tab_s.pop();
                }
                count -= 1;
            }
        }
    }
    *s = tab_s.join("");
}

pub fn do_operations(v: &mut Vec<String>) {
    let mut x: i32;
    let mut y: i32;
    for i in 0..v.len() {
        if v[i].contains('+') {
            let recup_value: Vec<&str> = v[i].split("+").collect();
            x = recup_value[0].parse().expect("Check value x");
            y = recup_value[1].parse().expect("Check value y");
            let add = x + y;
            v.remove(i);
            v.insert(i, add.to_string());
        }
        if v[i].contains('-') {
            let recup_value: Vec<&str> = v[i].split("-").collect();
            x = recup_value[0].parse().expect("Check value x");
            y = recup_value[1].parse().expect("Check value y");
            let sous = x - y;
            v.remove(i);
            v.insert(i, sous.to_string());
        }
    }
}
fn main() {
    let mut a = String::from("bpp--o+er+++sskroi-++lcw");
    let mut b: Vec<String> = vec!["2+2", "3+2", "10-3", "5+5"];

    delete_and_backspace(&mut a);
    do_operations(&mut b);

    println!("{:?}", (a, b));
}
