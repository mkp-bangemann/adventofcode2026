use std::collections::HashSet;
use std::fs;
use std::env;


fn get_trees(row: &str) -> Vec<usize> {
    let mut trees: Vec<usize> = vec![];
    for (i, character) in row.chars().enumerate() {
        if character == '#' {
            trees.push(i);
        }
    }
    trees
}

fn find_squares(forest: String) -> usize {
    // string of lines seperated by \n
    let lines = forest.split("\n");

    let mut squares = 0;

    for (y, row) in lines.clone().enumerate() {
        let trees: Vec<usize> = get_trees(row);
        
        if trees.len() < 2 {
            // rows with less then 2 trees, can't make a square
            continue;
        }

        // walk all other lines to find trees on same positions
        for (other_y, other_row) in lines.clone().enumerate() {
            if other_y <= y {
                // prevent double checking (prevents duplicate squares)
                // i would just slice lines if i knew how to
                continue;  
            }

            let other_trees: Vec<usize> = get_trees(other_row);

            if other_trees.len() < 2 {
                // rows with less then 2 trees, can't make a square
                continue;
            }
            
            // find intersecting trees
            // #..#.#.. 0,3,5       trees
            // #..#.#.# 0,3,5,7     other_trees_1
            // #...#... 0,6         other_trees_2
            // Total squares: {0,3,5} intersect {0,3,5,7} -> {0,3,5} - 1 = 2
            let trees: HashSet<usize> = trees.clone().into_iter().collect();
            let other_trees: HashSet<usize> = other_trees.clone().into_iter().collect();
            let intersection = trees.intersection(&other_trees);
            let intersection: isize = intersection.count().try_into().expect("convert intersection");

            println!("{row}");
            println!("{other_row}");

            print!("{} trees: ", y);
            for tree in trees.clone() {
                print!("{},", tree);
            }

            print!("   {} other_trees: ", other_y);
            for tree in other_trees.clone() {
                print!("{},", tree);
            }

            println!("  intersection {}", intersection);

            let found_squares = intersection - 1;
            if found_squares > 0 {
                let found_squares: usize = found_squares.try_into().expect("convert found squares");
                squares += found_squares;
            }
        }
    }

    squares
    
}

fn main() {
    let cwd = env::current_dir()
        .expect("Where am I?");
    let forest = cwd.join("input.txt");
    let forest = fs::read_to_string(forest)
        .expect("File could not be read");

    let squares = find_squares(forest);

    println!("{squares}");
}