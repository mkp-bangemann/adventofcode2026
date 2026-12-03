use std::collections::HashSet;
use std::collections::HashMap;
use std::fs;
use std::env;


fn get_trees(row: Vec<char>) -> Vec<usize> {
    let mut trees: Vec<usize> = vec![];
    for (i, character) in row.iter().enumerate() {
        if is_tree(*character) {
            trees.push(i);
        }
    }
    trees
}

fn is_tree(character: char) -> bool {
    character == '#'
}

fn print_row(row: Vec<char>) {
    for character in row {
        print!("{character}");
    }
    println!();
}

fn find_squares(forest: String) -> usize {
    // string of lines seperated by \n
    let forest = forest.split("\n");

    let mut squares = 0;

    let forest: Vec<Vec<char>> = forest.clone().map(|x| {
        let characters: Vec<char> = x.chars().collect();
        characters
    }).collect();

    for (y, row) in forest.iter().enumerate() {

        // if y > 10 {
        //     continue;
        // }
        // println!("y{} : ", y);
        // print_row(row.to_vec());
        print!("row");
        for r in row {
            print!("{r}")
        }
        println!("rowend");
        let trees: Vec<usize> = get_trees(forest[y].clone().to_vec());
        
        if trees.len() < 2 {
            // rows with less then 2 trees, can't make a square
            continue;
        }
        for t in trees.clone() {
            print!("{t},");
        }

        let mut tree_index_by_distance: HashMap<usize, Vec<usize>> = HashMap::new();
        for (i, tree_position) in trees.clone().iter().enumerate() {
            let mut next_index = i + 1;
            loop {
                if next_index >= trees.len() {
                    break;
                }

                let distance =  trees[next_index] - tree_position;
                
                tree_index_by_distance
                    .entry(distance)
                    .and_modify(|x| x.push(*tree_position))
                    .or_insert(vec![*tree_position]);

                next_index += 1;
            }
        }
        for (k, v) in tree_index_by_distance.clone() {
            print!("{k}: [");
            for vv in v {
                print!("{vv},")
            }
            println!("]")
        }

        for (distance, tree_index) in tree_index_by_distance {
            for candidate in tree_index {
                
                let y_distance = y + distance;
                let x_distance = candidate + distance;
                if y_distance >= forest.len() || x_distance >= forest[y_distance].len() {
                    continue;
                }
                let target_forest_row = &forest[y_distance];
                // println!("y{}, y_distance{}, candidate{}, x_distance{} : ", y, y_distance, candidate, x_distance);
                // print_row(target_forest_row.to_vec());
                if is_tree(target_forest_row[candidate]) && is_tree(target_forest_row[x_distance]) {
                    squares += 1;
                };   
            }
        }

        // // walk all other lines to find trees on same positions
        // for (other_y, other_row) in lines.clone().enumerate() {
        //     if !canditate_lines.contains(&other_y) {
        //         continue;  
        //     }

        //     let other_trees: Vec<usize> = get_trees(other_row);

        //     if other_trees.len() < 2 {
        //         // rows with less then 2 trees, can't make a square
        //         continue;
        //     }
            
        //     // find intersecting trees
        //     // #..#.#.. 0,3,5       trees
        //     // #..#.#.# 0,3,5,7     other_trees_1
        //     // #...#... 0,6         other_trees_2
        //     // Total squares: {0,3,5} intersect {0,3,5,7} -> {0,3,5} - 1 = 2
        //     let trees: HashSet<usize> = trees.clone().into_iter().collect();
        //     let other_trees: HashSet<usize> = other_trees.clone().into_iter().collect();
        //     let intersection = trees.intersection(&other_trees);
        //     let intersection: isize = intersection.count().try_into().expect("convert intersection");

        //     println!("{row}");
        //     println!("{other_row}");

        //     print!("{} trees: ", y);
        //     for tree in trees.clone() {
        //         print!("{},", tree);
        //     }

        //     print!("   {} other_trees: ", other_y);
        //     for tree in other_trees.clone() {
        //         print!("{},", tree);
        //     }

        //     println!("  intersection {}", intersection);

        //     let found_squares = intersection - 1;
        //     if found_squares > 0 {
        //         let found_squares: usize = found_squares.try_into().expect("convert found squares");
        //         squares += found_squares;
        //     }
        // }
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