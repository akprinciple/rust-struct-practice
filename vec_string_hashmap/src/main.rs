fn main() {
    let mut vector1: Vec<i32> = Vec::new();
    vector1.push(1);
    vector1.push(2);
    vector1.push(3);
    vector1.push(4);
    vector1.push(5);

    println!("{:?}", vector1);

    let b = vector1[4];
    println!("{}", b);

    let c = vector1.get(4);
    println!("{:?}", c);

    let d = vector1.get(5);
    println!("{:?}", d);

    for key in &vector1 {
        println!("The index of {} is {}", key, key - 1);
    }
    for key in &mut vector1 {
        *key = *key * 10;
    }
    println!("{:?}", vector1);

    // vector of struct
    #[derive(Debug)]
    struct Person {
        name: String,
        age: u8,
    }
    let mut vector2: Vec<Person> = Vec::new();
    vector2.push(Person {
        name: String::from("Alice"),
        age: 30,
    });
    vector2.push(Person {
        name: String::from("Bob"),
        age: 25,
    });
    println!("{:?}", vector2);
    for key in &vector2 {
        println!("my nme is {} and my age is {}", key.name, key.age);
    }
     
    #[derive(Debug)]
    struct Food {
        name: String,
        quantity: u32,
    }
    let mut vector3 : Vec<Food> = Vec::new();
    vector3.push(Food{
        name: String::from("Rice"),
        quantity: 10,
    });
    vector3.push(Food{
        name: String::from("Beans"),
        quantity: 20,
    });
    vector3.push(Food{
        name: String::from("Garri"),
        quantity: 5,
    });
    println!("{:?}", vector3);

    for i in &vector3{
        println!("I sell {:?} and the quantity av is {:?} congos", i.name, i.quantity);
    }
}
