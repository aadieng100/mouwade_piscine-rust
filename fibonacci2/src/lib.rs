pub fn fibonacci(n: u32) -> u32  {
    let mut array: Vec<u32> = vec![0,1];
    let mut add : u32;
    let index : usize = n.try_into().unwrap();

    if n >= 2{
        for _i in 1..n{
            add = array[array.len()-1]+array[array.len()-2];
            array.push(add);
        }
    }
    array[index]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = fibonacci(20);
        assert_eq!(result, 6765);
    }
}
