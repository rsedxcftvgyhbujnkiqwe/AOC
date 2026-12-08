pub fn solve(input: &String) -> (String, String) {
    let silver: String;
    let gold: String;

    let length = input.len();
    let string_input = input.to_string();
    let bytes = string_input.as_bytes();

    let mut seed = String::new();
    let mut start: i64 = 0;
    let mut pwlen: i64 = 0;
    let mut line = 0;
    let mut colon = false;

    for x in 0..length {
        let byte = bytes[x];
        match byte {
            b'a'..=b'z' => {
                if colon {
                    seed.push(byte as char);
                }
            }
            b'0'..=b'9' => {
                if colon {
                    if line == 1 {
                        start = start * 10 + (byte - b'0') as i64;
                    } else if line == 2 {
                        pwlen = pwlen * 10 + (byte - b'0') as i64;
                    }
                }
            }
            b':' => {
                colon = true;
            }
            b'\n' => {
                colon = false;
                line += 1;
            }
            _ => {}
        };
    }

    silver = find_password(&seed, start, pwlen);
    gold = find_password(&seed, start + 100000000000000, pwlen);

    (silver, gold)
}

fn find_password(seed: &String, start: i64, pwlen: i64) -> String {
    let seed_len = seed.len() as i64;
    let mut password = String::new();
    for i in 0..pwlen as i64 {
        let mut char_index = i + start - 1;
        loop {
            let step = (((char_index - seed_len) * 8 + 1).isqrt() - 1) / 2 + 1;
            let step_final_length = (step * (step + 1)) / 2 + seed_len;
            let diff = step_final_length - char_index;
            char_index = step - 1 + diff - 1;
            if char_index <= seed_len - 1 {
                password.push(seed.as_bytes()[char_index as usize] as char);
                break;
            }
        }
    }
    password
}
