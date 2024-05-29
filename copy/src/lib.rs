pub fn nbr_function(c: i32) -> (i32, f64, f64) {
    let d : f64 = c.into();
    (c , d.exp() , d.abs().ln())
}

pub fn str_function(a: String) -> (String, String) {
    let mut ftoa = Vec::new();
    let mut result = String::new();
    for a2 in a.split(" "){
        let mut atof: f64 = a2.parse().expect("not a number");
        atof = atof.exp();
        ftoa.push(atof.to_string());
        result = ftoa.join(" ");
    }
    (a , result)
}

pub fn vec_function(b: Vec<i32>) -> (Vec<i32>, Vec<f64>) {
    let mut result : Vec<f64> = vec![];
    for a in &b{
        let d : f64 = (*a).into();
        result.push(d.abs().ln());
    }
    (b,result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let a: i32 = 1;
        let b = String::from("1 2 4 5 6");
        let c = vec![1, 2, 4, 5];
    
        let result_a = nbr_function(a);
        let result_b = str_function(b);
        let result_c = vec_function(c);
        assert_eq!(result_a, (1, 2.718281828459045, 0.0));
        assert_eq!(result_b, ("1 2 4 5 6".to_string(), "2.718281828459045 7.38905609893065 54.598150033144236 148.4131591025766 403.4287934927351".to_string()));
        assert_eq!(result_c, (vec![1, 2, 4, 5], vec![0.0, 0.6931471805599453, 1.3862943611198906, 1.6094379124341003]));
    }
}
