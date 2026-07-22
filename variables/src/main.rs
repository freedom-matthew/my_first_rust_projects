struct Human {
    first_name: String,
    last_name: String,
    age: u8,
}

impl Human {
    fn get_older(&mut self) {
        self.age += 1;
    }

    fn full_name(&self) -> String {
        format!("{} {}", self.first_name, self.last_name)
    }
}

fn main() {
    let mut human = Human {
        first_name: String::from("John"),
        last_name: String::from("Smith"),
        age: 29,
    };

    human.get_older();

    println!("{} is {} years old", human.full_name(), human.age);
}
