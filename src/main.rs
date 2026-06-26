use std::collections;

fn main() {
    println!("{}", man());
    thy();
}

fn thy() {
    struct Person {name: String,}

    impl Person {
        fn new(name: &str) -> Person {
            Person { name: name.to_string() }
        }

        fn get_name(&self) -> &str {
            &self.name
        }
    }

    let yoo: Person = Person::new("jonhnhatan");
    println!("{}", Person::get_name(&yoo));
}

fn man() -> String {
    println!("Hello, world!");
    let (mut x, y): (i32, i64) = (20, 21_i64);

    println!("{} {}", x, y);
    String::from("damn")
}
