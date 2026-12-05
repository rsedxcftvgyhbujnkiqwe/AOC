pub fn solve(input: &String) -> (i64, i64) {
    let mut silver: i64 = 0;
    let mut gold: i64 = 0;

    let length = input.len();
    let string_input = input.to_string();
    let bytes = string_input.as_bytes();

    let mut pattern: Vec<u8> = Vec::new();
    let mut full_pattern: Vec<u8> = Vec::new();

    for x in 0..length {
        let byte = bytes[x];
        match byte {
            b'a'..b'z' | b'?' => {
                pattern.push(byte);
                full_pattern.push(byte);
            }
            b'\n' => {
                let min = calculate_fit(&pattern) as i64;
                silver += min;
                pattern.clear();
            }
            _ => {}
        };
    }

    gold += calculate_fit(&full_pattern) as i64;

    (silver, gold)
}

fn calculate_fit(pattern: &Vec<u8>) -> usize {
    let mut temp_pattern: Vec<u8>;
    let length = pattern.len();
    let mut fit;
    for i in 0..pattern.len() {
        temp_pattern = pattern[0..i + 1].to_vec();
        fit = true;
        for j in 0..length {
            let char = pattern[j];
            if char != b'?' {
                let temp_char = temp_pattern[j % (i + 1)];
                if temp_char != b'?' && temp_char != char {
                    fit = false;
                    break;
                } else if temp_char == b'?' {
                    temp_pattern[j % (i + 1)] = char;
                }
            }
        }
        if fit {
            return i + 1;
        }
    }
    length
}
