#[derive(Debug)]

pub struct Student( pub u32,pub String,pub String);


pub fn id(student: &Student)->u32 {
    student.0
}

pub fn first_name(student: &Student)-> String {
    student.1.to_string()
}

pub fn last_name(student: &Student)-> String {
    student.2.to_string()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let student = Student(20, "Pedro".to_string(), "Domingos".to_string());
        let test_first_name = first_name(&student);
        let test_id = id(&student);
        let test_last_name = last_name(&student);
        assert_eq!(test_first_name, "Pedro".to_string());
        assert_eq!(test_id, 20);
        assert_eq!(test_last_name, "Domingos".to_string());
    }
}
