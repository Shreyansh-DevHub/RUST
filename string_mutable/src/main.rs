fn main() {
    //mutable strings cannot be created normally we do have to make them directly from the string operator in the library.....
    let mut s = String::from("hello , ");
    s += "what is your name ?";
    println!("{s}");

}
