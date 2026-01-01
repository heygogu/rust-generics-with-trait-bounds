//Generics with some trait bound examples
//first we will start with a simple example

// Program for finding the first element from various type of vectors
use std::cmp::PartialEq;
fn main() {
    let v1 = vec![1, 2, 3, 4, 5];
    let v2 = vec![String::from("Hey"), String::from("Rohit")];
    let v3 = vec![1.1, 2.0, 3.0];
    //now normally I have to make three functions to handle this
    //but we will create a generic function to handle all 4

    println!("In v1: {}", find_first_el(v1.clone()).unwrap());
    println!("In v2: {}", find_first_el(v2.clone()).unwrap());
    println!("In v3: {}", find_first_el(v3).unwrap());

    //check if exist with a trait bound partialEq
    // because generics can not be compared with ==
    println!("{}", does_exist(v2, "Hey".to_string()));

    println!("Bigger element is {}", bigger_element(5, 9));
}

fn find_first_el<T>(vec: Vec<T>) -> Option<T> {
    return vec.into_iter().nth(0);
}

fn does_exist<T: PartialEq>(vec: Vec<T>, element: T) -> bool {
    let mut iter = vec.iter();
    while let Some(val) = iter.next() {
        if *val == element {
            return true;
        }
    }
    return false;
}

//and also they can not be compared
fn bigger_element<T: PartialOrd>(a: T, b: T) -> T {
    if a > b {
        return a;
    }
    return b;
}
