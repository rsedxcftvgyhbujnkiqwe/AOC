pub fn solve(input: &String) -> (i64, i64) {
    let mut silver: i64 = 0;
    let mut gold: i64 = 0;

    let length = input.len();
    let string_input = input.to_string();
    let bytes = string_input.as_bytes();

    let mut current: u8 = 0;
    let mut instruction: u8;
    let mut inst_index: usize;
    let mut inst_map: Vec<bool> = vec![false, false, false, false, false, false];

    for x in 0..length {
        let byte = bytes[x];
        (instruction, inst_index) = match byte {
            b'r' => (0, 0),
            b'o' => (1, 5),
            b'y' => (2, 4),
            b'g' => (3, 3),
            b'b' => (4, 2),
            b'v' => (5, 1),
            _ => break,
        };
        inst_map[inst_index] = true;
        gold += 6;

        let diff = ((instruction + 6 - current) % 6) as i64;
        silver += if diff == 0 { 6 } else { diff };
        current = instruction % 6;
    }

    gold -= 5;

    for x in (0..6).rev() {
        if !inst_map[x] { gold += 1 } else { break }
    }

    (silver, gold)
}
