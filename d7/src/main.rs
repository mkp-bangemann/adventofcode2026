use std::fs;
use std::env;
use std::collections::HashMap;

struct Point {
    x: i32,
    y: i32,
}

struct IsFrom {
    to_x: i32,
    to_y: i32,
    relative_point: String,
}
struct IsBetween {
    first_relative: String,
    second_relative: String,
}

enum Location {
    Point(Point),
    IsFrom(IsFrom),
    IsBetween(IsBetween),
}


fn parse_instruction(instruction: String) -> (String, Location) {
    // A is at 10606,13707
    // B is +17,-161 from A
    // D is between E and B

    // parse location name, instruction type and, coordinates or relative position and reference point
    let mut split = instruction.split(' ');
    // first is always name
    let name = String::from(split.next().expect(""));
    // second is always "is"
    split.next();
    // differs from here
    let decider = split.next().expect("");
    match decider {
        "at" => {
            let mut coords = split.next().expect("").split(",");
            let x: i32 = coords.next().expect("").parse().expect("");
            let y: i32 = coords.next().expect("").parse().expect("");
            (name, Location::Point(Point {x, y }))
        }
        "between" => {
            let first_relative = String::from(split.next().expect(""));
            split.next();  // word "and"
            let second_relative = String::from(split.next().expect(""));
            (name, Location::IsBetween(IsBetween { first_relative, second_relative }))
        },
        coord_block => {
            let mut coords = coord_block.split(",");
            let to_x: i32 = coords.next().expect("").parse().expect("");
            let to_y: i32 = coords.next().expect("").parse().expect("");
            split.next(); // word "from"
            let relative_point = String::from(split.next().expect(""));
            (name, Location::IsFrom(IsFrom { to_x, to_y, relative_point }))
        }
    }
}

type Instructions = HashMap<String, Location>;

fn get_or_panic(map: &Instructions, key: String) -> &Location {
    match map
        .get(&key) {
            Some(v) => v,
            None => panic!("Shovel is unrecoverable ≡(▔﹏▔)≡"),
        }
}

fn get_coords(instructions: &Instructions, location: &Location) -> Point {
    match location {
        Location::Point(location) => Point { x: location.x, y: location.y },
        Location::IsFrom(location) => {
            let from_point = get_coords(&instructions, {
                get_or_panic(&instructions, location.relative_point.clone())
            });

            let x = location.to_x + from_point.x;
            let y = location.to_y + from_point.y;
            Point { x, y }
        },
        Location::IsBetween(location) => {
            let first_point = get_coords(&instructions, {
                get_or_panic(&instructions, location.first_relative.clone())
            });
            let second_point = get_coords(&instructions, {
                get_or_panic(&instructions, location.second_relative.clone())
            });

            let x = (first_point.x + second_point.x) / 2;
            let y = (first_point.y + second_point.y) / 2;
            Point { x, y }
        }
    }
}

fn main() {
    let cwd = env::current_dir()
        .expect("Where am I?");
    let instructions_str = cwd.join("input.txt");
    let instructions_str = fs::read_to_string(instructions_str)
        .expect("File could not be read");

    // let instructions_str = String::from("");
    // first, parse all instructions, because earlier ones might depend on later ones.
    let mut instructions: Instructions = HashMap::new();
    for instruction in instructions_str.split("\n") {
        let instruction = String::from(instruction);
        let (name, location) = parse_instruction(instruction);
        instructions.insert(name, location);
    }

    let shovel = get_coords(&instructions, {
        get_or_panic(&instructions, String::from("SHOVEL"))
    });

    println!("The shovel is at {},{}", shovel.x, shovel.y);
}
