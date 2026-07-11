#[derive(Debug)]

struct User {
    name: String,
    email: String,
    active: bool,
    age: u8,
}

struct Area {
    length: u32,
    width: u32,
}
impl Area {
    fn area_method(&self) -> u32 {
        self.length * self.width
    }
}
impl User {
    fn user_associated_function(name: String, email: String, active: bool, age: u8) -> Self {
        Self {
            name: name,
            email: email,
            active: active,
            age: age,
        }
    }
}

fn main() {
    let new_user = User {
        name: String::from("Akeem"),
        email: String::from("Akeem@gmail.com"),
        active: true,
        age: 25,
    };
    let dimension = Area {
        length: 10,
        width: 20,
    };
    // rust struct practice
    let y = area(&dimension);
    println!("{}cm**2", y);
    // let user2 = User{
    //     name: String::from("Ak"),
    //     age: 22,
    //     ..new_user
    // // };
    // println!("{:?}", new_user);
    println!("{:?}", new_user.name);
    println!("{}", dimension.area_method());
    let another_user = User::user_associated_function(
        String::from("Moremi"),
        String::from("moremi@gm.com"),
        true,
        45,
    );
    println!("{:?}", another_user);
}

fn area(x: &Area) -> u32 {
    x.length * x.width
}
