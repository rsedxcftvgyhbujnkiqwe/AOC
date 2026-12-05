pub fn solve(input: &String) -> (i64, i64) {
    let mut silver: i64 = 0;
    let mut gold: i64 = 0;

    let length = input.len();
    let string_input = input.to_string();
    let bytes = string_input.as_bytes();

    let mut grid: Vec<Vec<usize>> = Vec::new();
    let mut row: Vec<usize> = Vec::new();
    let mut column: usize = 0;

    for x in 0..length {
        let byte = bytes[x];
        match byte {
            b'#' => {
                row.push(column);
                column += 1;
            }
            b'.' => {
                column += 1;
            }
            b'\n' => {
                grid.push(row.clone());
                row.clear();
                column = 0;
            }
            _ => {}
        };
    }

    let total_height = grid.len();

    //silver
    let mut width: usize;
    let mut bl;
    for (row_ind, row) in grid.iter().enumerate() {
        for (col_ind, tree) in row.iter().enumerate() {
            for other_row_tree in &row[col_ind + 1..] {
                width = other_row_tree - tree;
                if width + row_ind >= total_height {
                    continue;
                }
                bl = false;
                for bottom_tree in &grid[row_ind + width] {
                    if bottom_tree == tree {
                        bl = true
                    } else if bottom_tree > tree && !bl {
                        break;
                    } else if bottom_tree == other_row_tree && bl {
                        silver += 1;
                        break;
                    } else if bottom_tree > other_row_tree {
                        break;
                    }
                }
            }
        }
    }

    let mut diff_y;
    let mut diff_x;
    let mut br;
    //gold
    for (row_ind, row) in grid.iter().enumerate() {
        for tree in row {
            //fuck it
            for (mut row_ind_2, row_2) in grid[row_ind..].iter().enumerate() {
                row_ind_2 += row_ind;
                for tree2 in row_2 {
                    if tree2 <= tree {
                        continue;
                    }
                    diff_y = row_ind_2 - row_ind;
                    diff_x = tree2 - tree;
                    if row_ind_2 + diff_x >= total_height || *tree < diff_y {
                        continue;
                    }
                    br = false;
                    for tree3 in &grid[row_ind_2 + diff_x] {
                        if *tree3 == tree2 - diff_y {
                            br = true;
                            break;
                        }
                        if *tree3 > tree2 - diff_y {
                            break;
                        }
                    }
                    if !br {
                        continue;
                    }
                    for tree4 in &grid[row_ind + diff_x] {
                        if *tree4 == tree - diff_y {
                            gold += 1;
                            break;
                        }
                        if *tree4 > tree - diff_y {
                            break;
                        }
                    }
                }
            }
        }
    }
    (silver, gold)
}
