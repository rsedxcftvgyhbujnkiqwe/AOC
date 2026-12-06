use std::collections::{HashMap, hash_map::Entry};

pub fn solve(input: &String) -> (i64, (i32, i32)) {
    let mut silver: i64 = 0;
    let mut gold: (i32, i32) = (-1, -1);

    let length = input.len();
    let string_input = input.to_string();
    let bytes = string_input.as_bytes();

    let mut grid_map: HashMap<i32, Vec<i32>> = HashMap::new();
    let mut running: i32 = 0;
    let mut current: i32 = 0;
    let mut connections: Vec<i32> = Vec::new();

    for x in 0..length {
        let byte = bytes[x];
        match byte {
            b'0'..=b'9' => {
                running = running * 10 + (byte - b'0') as i32;
            }
            b'-' => {
                current = running;
                running = 0;
            }
            b',' => {
                connections.push(running);
                running = 0;
            }
            b'\n' => {
                connections.push(running);

                match grid_map.entry(current) {
                    Entry::Occupied(mut entry) => {
                        let vec = entry.get_mut();
                        vec.extend(&connections);
                    }
                    Entry::Vacant(entry) => {
                        entry.insert(connections.clone());
                    }
                }
                for conn in &connections {
                    match grid_map.entry(*conn) {
                        Entry::Occupied(mut entry) => {
                            let vec = entry.get_mut();
                            vec.push(current);
                        }
                        Entry::Vacant(entry) => {
                            entry.insert(vec![current]);
                        }
                    }
                }

                running = 0;
                current = 0;
                connections.clear();
            }
            _ => {}
        };
    }

    let mut maps: Vec<HashMap<i32, i32>> = Vec::new();

    let mut corners: Vec<i32> = Vec::new();

    for (key, value) in grid_map.iter() {
        if value.len() == 2 {
            maps.push(distance_graph(*key, &grid_map));
            corners.push(*key);
        }
    }

    let mut bad_match: bool;
    for key in grid_map.keys() {
        let dist = *maps[0].get(key).unwrap();
        bad_match = false;
        for map in &maps {
            if *map.get(key).unwrap() != dist {
                bad_match = true;
                break;
            }
        }
        if !bad_match {
            silver = *key as i64;
            break;
        }
    }

    //id rotate and manip one grid but im too lazy honestly
    let mut solution: (i32, i32);
    for corner in corners {
        let neighbors = grid_map.get(&corner).unwrap();
        solution = check_for_solution(&calculate_coordinates(
            corner,
            neighbors[0],
            neighbors[1],
            &grid_map,
        ));
        if solution != (-1, -1) {
            gold = solution;
            break;
        }
        solution = check_for_solution(&calculate_coordinates(
            corner,
            neighbors[1],
            neighbors[0],
            &grid_map,
        ));
        if solution != (-1, -1) {
            gold = solution;
            break;
        }
    }
    (silver, gold)
}

struct MinQueue {
    queue: Vec<(i32, i32)>,
}

impl MinQueue {
    pub fn new() -> Self {
        Self { queue: vec![] }
    }
    pub fn push(&mut self, node: i32, distance: i32) {
        let mut ind = self.queue.len();
        for i in 0..self.queue.len() {
            if self.queue[i].1 > distance {
                ind = i;
                break;
            }
        }
        self.queue.insert(ind, (node, distance));
    }
    pub fn select(&mut self) -> (i32, i32) {
        if self.queue.len() == 0 {
            return (-1, -1);
        }
        self.queue.remove(0)
    }
    pub fn empty(&self) -> bool {
        self.queue.len() == 0
    }
    pub fn select_value(&mut self, value: i32) -> (i32, i32) {
        if self.queue.len() == 0 {
            return (-1, -1);
        }
        let mut ind = -1;
        for i in 0..self.queue.len() {
            if self.queue[i].0 == value {
                ind = i as i32;
                break;
            }
        }
        if ind == -1 {
            return (-1, -1);
        }
        self.queue.remove(ind as usize)
    }
}

fn distance_graph(start_point: i32, map: &HashMap<i32, Vec<i32>>) -> HashMap<i32, i32> {
    let mut distances: HashMap<i32, i32> = HashMap::new();
    for key in map.keys() {
        distances.insert(*key, i32::MAX);
    }
    distances.insert(start_point, 0);
    let mut queue: MinQueue = MinQueue::new();
    queue.push(start_point, 0);
    let mut neighbors: &Vec<i32>;
    let mut current: (i32, i32);
    let mut dist: i32;
    loop {
        current = queue.select();
        neighbors = map.get(&current.0).unwrap();
        dist = current.1 + 1;
        for n in neighbors {
            if dist < *distances.get(n).unwrap() {
                distances.insert(*n, dist);
                queue.push(*n, dist);
            }
        }
        if queue.empty() {
            break;
        }
    }
    distances
}

fn calculate_coordinates(
    origin: i32,
    x_int: i32,
    y_int: i32,
    connections: &HashMap<i32, Vec<i32>>,
) -> HashMap<i32, (i32, i32)> {
    let mut coordinate_grid: HashMap<i32, (i32, i32)> = HashMap::new();
    coordinate_grid.insert(origin, (0, 0));
    coordinate_grid.insert(x_int, (1, 0));
    coordinate_grid.insert(y_int, (0, 1));
    let mut current = (x_int, (1, 0));
    loop {
        let mut end = false;
        for neighbor in connections.get(&current.0).unwrap() {
            if !coordinate_grid.contains_key(neighbor) {
                let num_neighbors = connections.get(neighbor).unwrap().len();
                if num_neighbors < 4 {
                    let new_coords = (current.1.0 + 1, current.1.1);
                    coordinate_grid.insert(*neighbor, new_coords);
                    if num_neighbors == 2 {
                        end = true;
                    }
                    current = (*neighbor, new_coords);
                    break;
                }
            }
        }
        if end {
            break;
        }
    }
    current = (y_int, (0, 1));
    loop {
        let mut end = false;
        for neighbor in connections.get(&current.0).unwrap() {
            if !coordinate_grid.contains_key(neighbor) {
                let num_neighbors = connections.get(neighbor).unwrap().len();
                if num_neighbors < 4 {
                    let new_coords = (current.1.0, current.1.1 + 1);
                    coordinate_grid.insert(*neighbor, new_coords);
                    if num_neighbors == 2 {
                        end = true;
                    }
                    current = (*neighbor, new_coords);
                    break;
                }
            }
        }
        if end {
            break;
        }
    }
    let mut queue: MinQueue = MinQueue::new();

    for (light, neighbors) in connections {
        if coordinate_grid.contains_key(light) {
            continue;
        }
        let mut unknown_count = 4;
        for n in neighbors {
            if coordinate_grid.contains_key(n) {
                unknown_count -= 1
            }
        }
        queue.push(*light, unknown_count);
    }
    let mut current: (i32, i32);
    loop {
        current = queue.select();
        let mut new_coord = (0, 0);
        for n in connections.get(&current.0).unwrap() {
            match coordinate_grid.entry(*n) {
                Entry::Occupied(entry) => {
                    let val = entry.get();
                    new_coord.0 = if val.0 > new_coord.0 {
                        val.0
                    } else {
                        new_coord.0
                    };
                    new_coord.1 = if val.1 > new_coord.1 {
                        val.1
                    } else {
                        new_coord.1
                    };
                }
                Entry::Vacant(_) => {
                    let cur_n = queue.select_value(*n);
                    queue.push(*n, cur_n.1 - 1);
                }
            }
        }
        coordinate_grid.insert(current.0, new_coord);
        if queue.empty() {
            break;
        }
    }
    coordinate_grid
}

fn check_for_solution(grid: &HashMap<i32, (i32, i32)>) -> (i32, i32) {
    let id_1 = grid.get(&1).unwrap();
    let id_2 = grid.get(&2).unwrap();
    let id_3 = grid.get(&3).unwrap();

    let offset_x = 47 - id_1.0;
    let offset_y = 30 - id_1.1;

    if id_2.0 + offset_x == 29
        && id_2.1 + offset_y == 59
        && id_3.0 + offset_x == 56
        && id_3.1 + offset_y == 35
    {
        let val = *grid.get(&2026).unwrap();
        return (val.0 + offset_x, val.1 + offset_y);
    } else {
        return (-1, -1);
    }
}
