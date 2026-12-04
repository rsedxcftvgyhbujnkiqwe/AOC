pub fn solve(input: &String) -> (i64, i64) {
    let silver: i64;
    let gold: i64;

    let length = input.len();
    let string_input = input.to_string();
    let bytes = string_input.as_bytes();

    let mut count_vec: Vec<(i32, i32)> = Vec::new();

    let mut count_index: usize;
    let mut count_len = 0;
    let mut running: i32 = 0;
    let mut count_current;
    for x in 0..length {
        let byte = bytes[x];
        match byte {
            b'0'..=b'9' => {
                running = running * 10 + (byte - b'0') as i32;
            }
            b'\n' => {
                count_index = usize::MAX;
                for (index, count) in count_vec.iter().enumerate() {
                    if count.0 == running {
                        count_index = index;
                    }
                }
                (count_index, count_current) = if count_index == usize::MAX {
                    count_vec.push((running, 1));
                    count_len += 1;
                    (count_len - 1, 1)
                } else {
                    count_vec[count_index].1 += 1;
                    (count_index, count_vec[count_index].1)
                };

                for i in (0..count_index).rev() {
                    if count_vec[i].1 < count_current {
                        count_vec.swap(i, i + 1);
                    } else {
                        break;
                    }
                }

                running = 0;
            }
            _ => {}
        }
    }

    silver = count_vec[0].0 as i64 * count_vec[1].0 as i64 * count_vec[2].0 as i64;
    gold = count_vec[count_len - 1].0 as i64
        * count_vec[count_len - 2].0 as i64
        * count_vec[count_len - 3].0 as i64;

    (silver, gold)
}
