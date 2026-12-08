use std::collections::{HashMap, HashSet, hash_map::Entry};
use std::mem::take;

pub fn solve(input: &String) -> (i64, i64) {
    let mut silver: i64 = 0;
    let mut gold: i64 = 0;

    let length = input.len();
    let string_input = input.to_string();
    let bytes = string_input.as_bytes();

    let mut labels: Vec<String> = Vec::new();
    let mut coords: Vec<i32> = Vec::new();

    let mut current: String = String::new();
    let mut negative: bool = false;
    let mut running: i32 = 0;
    let mut mode: u8 = b'0';

    let mut coordinate_map: HashMap<String, (i32, i32)> = HashMap::new();
    let mut offsets_map: Vec<(String, String, (i32, i32))> = Vec::new();
    let mut betweens_map: Vec<(String, String, String)> = Vec::new();

    for x in 0..length {
        let byte = bytes[x];
        match byte {
            b'A'..=b'Z' => {
                current.push(byte as char);
            }
            b'0'..=b'9' => {
                running = running * 10 + (byte - b'0') as i32;
            }
            b'a'..=b'z' => {
                mode = byte;
            }
            b'-' => {
                negative = true;
            }
            b' ' => {
                if !current.is_empty() {
                    labels.push(take(&mut current))
                } else if coords.len() > 0 {
                    coords.push(running * if negative { -1 } else { 1 })
                }

                negative = false;
                running = 0;
            }
            b',' => {
                coords.push(running * if negative { -1 } else { 1 });
                negative = false;
                running = 0;
            }
            b'\n' => {
                if !current.is_empty() {
                    labels.push(take(&mut current))
                } else if coords.len() > 0 {
                    coords.push(running * if negative { -1 } else { 1 })
                }
                match mode {
                    b't' => {
                        coordinate_map.insert(take(&mut labels[0]), (coords[0], coords[1]));
                    }
                    b'm' => {
                        offsets_map.push((
                            take(&mut labels[0]),
                            take(&mut labels[1]),
                            (coords[0], coords[1]),
                        ));
                    }
                    b'd' => {
                        betweens_map.push((
                            take(&mut labels[0]),
                            take(&mut labels[1]),
                            take(&mut labels[2]),
                        ));
                    }
                    _ => {
                        panic!("wat")
                    }
                }
                negative = false;
                running = 0;
                labels.clear();
                coords.clear();
            }

            _ => {}
        };
    }

    let mut queue: MinQueue = MinQueue::new();
    let mut all_offsets: HashMap<(String, String), (i32, i32)> = HashMap::new();

    let mut relations: HashMap<String, HashSet<String>> = HashMap::new();

    for offset in &offsets_map {
        let base = &offset.0;
        let dest = &offset.1;
        let offset_coords = offset.2;
        all_offsets.insert(
            (base.to_string(), dest.to_string()),
            (offset_coords.0 * -1, offset_coords.1 * -1),
        );
        all_offsets.insert((dest.to_string(), base.to_string()), offset_coords);
    }

    for i in 0..betweens_map.len() - 1 {
        let first = &betweens_map[i];
        for j in i + 1..betweens_map.len() {
            let second = &betweens_map[j];

            if (first.1 == second.1 || first.1 == second.2)
                && (first.2 == second.2 || first.2 == second.1)
            {
                offsets_map.push((first.0.clone(), second.0.clone(), (0, 0)));
            } else if first.0 == second.0 {
                if first.1 == second.1 {
                    offsets_map.push((first.2.clone(), second.2.clone(), (0, 0)));
                } else if first.1 == second.2 {
                    offsets_map.push((first.2.clone(), second.1.clone(), (0, 0)));
                } else if first.2 == second.2 {
                    offsets_map.push((first.1.clone(), second.1.clone(), (0, 0)));
                } else if first.2 == second.1 {
                    offsets_map.push((first.1.clone(), second.2.clone(), (0, 0)));
                }
            } else {
                match (
                    all_offsets.get(&(first.1.clone(), second.1.clone())),
                    all_offsets.get(&(first.2.clone(), second.2.clone())),
                ) {
                    (Some(left_coords), Some(right_coords)) => {
                        let new_off_x = (left_coords.0 + right_coords.0) / 2;
                        let new_off_y = (left_coords.1 + right_coords.1) / 2;
                        offsets_map.push((
                            second.0.clone(),
                            first.0.clone(),
                            (new_off_x, new_off_y),
                        ));
                    }
                    _ => {}
                }
                match (
                    all_offsets.get(&(first.1.clone(), second.2.clone())),
                    all_offsets.get(&(first.2.clone(), second.1.clone())),
                ) {
                    (Some(left_coords), Some(right_coords)) => {
                        let new_off_x = (left_coords.0 + right_coords.0) / 2;
                        let new_off_y = (left_coords.1 + right_coords.1) / 2;
                        offsets_map.push((
                            second.0.clone(),
                            first.0.clone(),
                            (new_off_x, new_off_y),
                        ));
                    }
                    _ => {}
                }
            }
        }
    }

    for offset in &offsets_map {
        let base = &offset.0;
        let dest = &offset.1;
        let offset_coords = offset.2;
        let mut priority = 1;
        if coordinate_map.contains_key(dest) {
            priority -= 1
        }
        if coordinate_map.contains_key(base) {
            priority -= 1
        }
        if priority >= 0 {
            queue.push(
                UnknownType::Offset(base.to_string(), dest.to_string(), offset_coords),
                priority,
            );
        }
        all_offsets.insert((dest.to_string(), base.to_string()), offset_coords);
        match relations.entry(base.to_string()) {
            Entry::Occupied(mut entry) => {
                let set = entry.get_mut();
                set.insert(dest.to_string());
            }
            Entry::Vacant(entry) => {
                let mut set = HashSet::new();
                set.insert(dest.to_string());
                entry.insert(set);
            }
        }
        match relations.entry(dest.to_string()) {
            Entry::Occupied(mut entry) => {
                let set = entry.get_mut();
                set.insert(base.to_string());
            }
            Entry::Vacant(entry) => {
                let mut set = HashSet::new();
                set.insert(base.to_string());
                entry.insert(set);
            }
        }
    }

    for between in &betweens_map {
        let base = &between.0;
        let d1 = &between.1;
        let d2 = &between.2;
        let mut priority = 2;
        if coordinate_map.contains_key(base) {
            priority -= 1
        }
        if coordinate_map.contains_key(d1) {
            priority -= 1
        }
        if coordinate_map.contains_key(d2) {
            priority -= 1
        }
        if priority >= 0 {
            queue.push(
                UnknownType::Between(base.to_string(), d1.to_string(), d2.to_string()),
                priority,
            );
        }
        match relations.entry(base.to_string()) {
            Entry::Occupied(mut entry) => {
                let set = entry.get_mut();
                set.insert(d1.to_string());
                set.insert(d2.to_string());
            }
            Entry::Vacant(entry) => {
                let mut set = HashSet::new();
                set.insert(d1.to_string());
                set.insert(d2.to_string());
                entry.insert(set);
            }
        }
        match relations.entry(d1.to_string()) {
            Entry::Occupied(mut entry) => {
                let set = entry.get_mut();
                set.insert(base.to_string());
                set.insert(d2.to_string());
            }
            Entry::Vacant(entry) => {
                let mut set = HashSet::new();
                set.insert(base.to_string());
                set.insert(d2.to_string());
                entry.insert(set);
            }
        }
        match relations.entry(d2.to_string()) {
            Entry::Occupied(mut entry) => {
                let set = entry.get_mut();
                set.insert(d1.to_string());
                set.insert(base.to_string());
            }
            Entry::Vacant(entry) => {
                let mut set = HashSet::new();
                set.insert(d1.to_string());
                set.insert(base.to_string());
                entry.insert(set);
            }
        }
    }

    let mut item: (UnknownType, i32);

    let mut stale_steps = 0;

    loop {
        let mut progress = false;
        item = queue.select();
        match &item.0 {
            UnknownType::Offset(b1, b2, (x_offset, y_offset)) => {
                match (coordinate_map.get(b1), coordinate_map.get(b2)) {
                    (Some(_), Some(_)) => {}
                    (Some(coords), None) => {
                        coordinate_map
                            .insert(b2.to_string(), (coords.0 - x_offset, coords.1 - y_offset));
                        decrement_maps(&b2, &mut queue);
                        progress = true;
                    }
                    (None, Some(coords)) => {
                        coordinate_map
                            .insert(b1.to_string(), (coords.0 + x_offset, coords.1 + y_offset));
                        decrement_maps(&b1, &mut queue);
                        progress = true;
                    }
                    (None, None) => {
                        queue.push(item.0.clone(), item.1);
                    }
                }
            }
            UnknownType::Between(middle, left, right) => {
                match (
                    coordinate_map.get(left),
                    coordinate_map.get(middle),
                    coordinate_map.get(right),
                ) {
                    (Some(_), Some(_), Some(_)) => {}
                    (Some(left_coords), None, Some(right_coords)) => {
                        let mid_x = right_coords.0 - (right_coords.0 - left_coords.0) / 2;
                        let mid_y = right_coords.1 - (right_coords.1 - left_coords.1) / 2;
                        coordinate_map.insert(middle.to_string(), (mid_x, mid_y));
                        decrement_maps(&middle, &mut queue);
                        progress = true;
                    }
                    (Some(left_coords), Some(middle_coords), None) => {
                        let right_x = middle_coords.0 * 2 - left_coords.0;
                        let right_y = middle_coords.1 * 2 - left_coords.1;
                        coordinate_map.insert(right.to_string(), (right_x, right_y));
                        decrement_maps(&right, &mut queue);
                        progress = true;
                    }
                    (None, Some(middle_coords), Some(right_coords)) => {
                        let left_x = middle_coords.0 * 2 - right_coords.0;
                        let left_y = middle_coords.1 * 2 - right_coords.1;
                        coordinate_map.insert(left.to_string(), (left_x, left_y));
                        decrement_maps(&left, &mut queue);
                        progress = true;
                    }
                    (Some(left_coords), None, None) => {
                        match all_offsets.get(&(middle.to_string(), right.to_string())) {
                            Some(offset) => {
                                let middle_x = left_coords.0 + offset.0;
                                let middle_y = left_coords.1 + offset.1;
                                let right_x = left_coords.0 + offset.0 * 2;
                                let right_y = left_coords.1 + offset.1 * 2;
                                coordinate_map.insert(middle.to_string(), (middle_x, middle_y));
                                decrement_maps(&middle, &mut queue);
                                coordinate_map.insert(right.to_string(), (right_x, right_y));
                                decrement_maps(&right, &mut queue);
                                progress = true;
                            }
                            None => {
                                queue.push(item.0.clone(), item.1);
                            }
                        }
                    }
                    (None, None, Some(right_coords)) => {
                        match all_offsets.get(&(left.to_string(), middle.to_string())) {
                            Some(offset) => {
                                let middle_x = right_coords.0 - offset.0;
                                let middle_y = right_coords.1 - offset.1;
                                let left_x = right_coords.0 - offset.0 * 2;
                                let left_y = right_coords.1 - offset.1 * 2;
                                coordinate_map.insert(middle.to_string(), (middle_x, middle_y));
                                decrement_maps(&middle, &mut queue);
                                coordinate_map.insert(left.to_string(), (left_x, left_y));
                                decrement_maps(&left, &mut queue);
                                progress = true;
                            }
                            None => {
                                queue.push(item.0.clone(), item.1);
                            }
                        }
                    }
                    (None, Some(middle_coords), None) => {
                        match all_offsets.get(&(left.to_string(), right.to_string())) {
                            Some(offset) => {
                                let left_x = middle_coords.0 - offset.0 / 2;
                                let left_y = middle_coords.1 - offset.1 / 2;
                                let right_x = middle_coords.0 + offset.0 / 2;
                                let right_y = middle_coords.1 + offset.1 / 2;
                                coordinate_map.insert(left.to_string(), (left_x, left_y));
                                decrement_maps(&left, &mut queue);
                                coordinate_map.insert(right.to_string(), (right_x, right_y));
                                decrement_maps(&right, &mut queue);
                                progress = true;
                            }
                            None => {
                                queue.push(item.0.clone(), item.1);
                            }
                        }
                    }
                    (None, None, None) => {
                        queue.push(item.0.clone(), item.1);
                    }
                };
            }
        }

        if !progress {
            stale_steps += 1;
        } else {
            stale_steps = 0
        }

        if queue.empty() || stale_steps > queue.queue.len() {
            break;
        }
    }

    //silver lol
    println!("{:?}", coordinate_map.get("SHOVEL"));

    //gold lol
    println!("{:?}", coordinate_map.get("X"));

    (silver, gold)
}

fn decrement_maps(base: &String, queue: &mut MinQueue) {
    for dec in queue.select_value(base) {
        queue.push(dec.0, dec.1 - 1);
    }
}

#[derive(PartialEq, Debug, Clone)]
enum UnknownType {
    Offset(String, String, (i32, i32)),
    Between(String, String, String),
}

struct MinQueue {
    queue: Vec<(UnknownType, i32)>,
}

impl MinQueue {
    pub fn new() -> Self {
        Self { queue: vec![] }
    }
    pub fn push(&mut self, node: UnknownType, distance: i32) {
        let mut ind = self.queue.len();
        for i in 0..self.queue.len() {
            if self.queue[i].1 > distance {
                ind = i;
                break;
            }
        }
        self.queue.insert(ind, (node, distance));
    }
    pub fn select(&mut self) -> (UnknownType, i32) {
        if self.queue.len() == 0 {
            return (
                UnknownType::Between(String::new(), String::new(), String::new()),
                -1,
            );
        }
        self.queue.remove(0)
    }
    pub fn empty(&self) -> bool {
        self.queue.len() == 0
    }
    pub fn select_value(&mut self, value: &String) -> Vec<(UnknownType, i32)> {
        let mut return_vec: Vec<(UnknownType, i32)> = Vec::new();
        for i in (0..self.queue.len()).rev() {
            match &self.queue[i].0 {
                UnknownType::Offset(b1, b2, _) => {
                    if *b1 == *value || *b2 == *value {
                        return_vec.push(self.queue.remove(i));
                    }
                }
                UnknownType::Between(b1, b2, b3) => {
                    if *b1 == *value || *b2 == *value || *b3 == *value {
                        return_vec.push(self.queue.remove(i));
                    }
                }
            }
        }
        return_vec
    }
}
