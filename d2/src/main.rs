use std::fs;
use std::env;

const PATTERN: &str = "roygbv";

fn travel(current_position: &char, instruction: &char) -> usize {
    let index_of_current_position = {
        PATTERN
            .chars()
            .position(|x| x == *current_position).unwrap()
    };
    let sliced_strip = {
        PATTERN[index_of_current_position + 1..]
            .to_owned()
        +
        &PATTERN[0..index_of_current_position + 1]
    };
    
    let index_of_instructed_position = {
        sliced_strip
            .chars()
            .position(|x| x == *instruction)
            .unwrap()
    };
    index_of_instructed_position + 1
}

fn rearrange(instructions: String) -> String {
    let optimal_ordering: std::str::Chars<'_> = "rvbgyo".chars();
    let mut rearranged_instructions: String = "".to_owned();

    for character in optimal_ordering {
        // What is a map?
        let characters_in_instructions = {
            instructions
                .chars()
                .filter(|c| *c == character)
                .count()
        };
        let repeated_character = {
            String::from(character)
                .repeat(characters_in_instructions)
        };
        rearranged_instructions.push_str(&repeated_character);
    }
    rearranged_instructions
}

fn main() {
    let mut total_distance: usize = 0;
    let mut current_position: char = 'r';
    
    let cwd = env::current_dir()
        .expect("Where am I?");
    let instructions = cwd.join("2_1_input.txt");
    let instructions = fs::read_to_string(instructions)
        .expect("File could not be read");

    let instructions = rearrange(instructions);

    for instruction in instructions.chars() {
        total_distance += travel(&current_position, &instruction);
        current_position = instruction;
    }
    println!("{total_distance}")
}