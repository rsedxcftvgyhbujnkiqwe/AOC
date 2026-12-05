use std::collections::{HashMap, hash_map::Entry};

#[derive(Debug, Clone)]
enum Button {
    Add(i32),
    Multiply(i32),
    Divide(i32),
    Replace((i32, i32)),
    Octal,
}

pub fn solve(input: &String) -> (i64, i64) {
    let mut silver: i64 = 0;
    let mut gold: i64 = 0;

    let length = input.len();
    let string_input = input.to_string();
    let bytes = string_input.as_bytes();

    let mut first: i32 = 0;
    let mut running: i32 = 0;
    let mut replace: bool = false;
    let mut mult: bool = false;
    let mut div: bool = false;
    let mut oct: bool = false;
    let mut bksp: bool = false;

    let mut buttons: Vec<Button> = Vec::new();

    for x in 0..length {
        let byte = bytes[x];
        match byte {
            b'0'..=b'9' => {
                running = running * 10 + (byte - b'0') as i32;
            }
            b'-' => {
                first = running;
                replace = true;
                running = 0;
            }
            b'b' => {
                bksp = true;
            }
            b'o' => {
                oct = true;
            }
            b'*' => {
                mult = true;
            }
            b'/' => {
                div = true;
            }
            b']' => {
                if replace {
                    buttons.push(Button::Replace((first, running)))
                } else if bksp {
                    buttons.push(Button::Divide(10))
                } else if oct {
                    buttons.push(Button::Octal)
                } else if mult {
                    buttons.push(Button::Multiply(running))
                } else if div {
                    buttons.push(Button::Divide(running))
                } else {
                    buttons.push(Button::Add(running))
                }
                running = 0;
                replace = false;
                bksp = false;
                oct = false;
                mult = false;
                div = false;
            }
            _ => {}
        };
    }

    let mut map: HashMap<i32, u8> = HashMap::new();
    map.insert(0, 7);

    for b in &buttons {
        perform_step(0, b, 1, &mut map, &buttons);
    }

    for key in map.keys() {
        silver += *key as i64;
    }

    let mut reverse_replace_map: HashMap<(i32, i32), HashMap<i32, Vec<i32>>> = HashMap::new();
    for b in &buttons {
        match b {
            Button::Replace((t, r)) => {
                let mut replacement: i32;
                let mut rev_map: HashMap<i32, Vec<i32>> = HashMap::new();
                for i in 0..10000 {
                    replacement = transform(i, b);
                    match rev_map.entry(replacement) {
                        Entry::Occupied(mut entry) => {
                            let val: &mut Vec<i32> = entry.get_mut();
                            val.push(i);
                        }
                        Entry::Vacant(entry) => {
                            entry.insert(vec![i]);
                        }
                    }
                }
                reverse_replace_map.insert((*t, *r), rev_map);
            }
            _ => {}
        }
    }

    let mut visited: Vec<bool> = vec![false; 10_000];
    visited[0] = true;
    let mut queue: Vec<i32> = vec![0];

    let mut transformed: i32;
    let mut item: i32;
    loop {
        item = queue.remove(0);
        for b in &buttons {
            transformed = transform(item, b);
            if transformed >= 10_000 {
                continue;
            }
            if !visited[transformed as usize] {
                queue.push(transformed);
                visited[transformed as usize] = true;
            }
        }
        if queue.is_empty() {
            break;
        }
    }

    for i in 0..10_000 {
        if visited[i] {
            gold += i as i64;
        }
    }

    (silver, gold)
}

//silver
fn perform_step(
    input: i32,
    button: &Button,
    step: u8,
    map: &mut HashMap<i32, u8>,
    buttons: &Vec<Button>,
) {
    let inserted = check_insert(input, button, step, map);
    if !inserted.0 {
        return;
    }

    if step != 4 {
        for b in buttons {
            perform_step(inserted.1, b, step << 1, map, buttons);
        }
    }
}

fn check_insert(input: i32, button: &Button, step: u8, map: &mut HashMap<i32, u8>) -> (bool, i32) {
    let value = transform(input, button);
    match map.entry(value) {
        Entry::Occupied(mut entry) => {
            let val: &mut u8 = entry.get_mut();
            if *val & step == step {
                return (false, value);
            }
            *val |= step;
        }
        Entry::Vacant(entry) => {
            entry.insert(step);
        }
    }
    (true, value)
}

fn transform(input: i32, button: &Button) -> i32 {
    match *button {
        Button::Add(val) => input * 10 + val,
        Button::Multiply(val) => input * val,
        Button::Divide(val) => input / val,
        Button::Replace((target, replacement)) => replace_digits(input, target, replacement),
        Button::Octal => octal(input),
    }
}

fn replace_digits(input: i32, target: i32, replacement: i32) -> i32 {
    let mut input_val = input;
    let mut final_val = 0;
    let mut count = 0;
    let mut digit;
    loop {
        digit = input_val % 10;
        digit = if digit == target { replacement } else { digit };
        final_val += digit * 10_i32.pow(count);
        input_val /= 10;
        count += 1;
        if input_val == 0 {
            break;
        }
    }
    final_val
}

fn octal(input: i32) -> i32 {
    let mut input_val = input;
    let mut final_val = 0;
    let mut count = 0;
    let mut digit;
    loop {
        digit = input_val % 8;
        final_val += digit * 10_i32.pow(count);
        input_val /= 8;
        count += 1;
        if input_val == 0 {
            break;
        };
    }
    final_val
}
