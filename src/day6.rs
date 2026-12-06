use std::collections::HashSet;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::fmt;

struct Light {
    id : i32,
    neighbors : HashSet<i32>,
    visited : bool
}

impl Light{
    fn new (id : i32) -> Light {
        Light {id : id, neighbors : HashSet::new(), visited : false}
    }

    fn amount_of_neighbors (&self) -> usize {
        self.neighbors.len()
    }

    fn add_neighbor(&mut self, other : i32) {
        self.neighbors.insert(other);
    }
}

impl Hash for Light {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
        self.visited.hash(state);
    }
}

impl PartialEq for Light {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.visited == other.visited
    }
}

impl Eq for Light {}

impl fmt::Display for Light{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Id: {}, Visited: {}, Neighbors: {}", self.id, self.visited, self.neighbors.len())
    }
}

pub fn solve(input : String) -> String {
    let mut lights : HashMap<i32,Light> = HashMap::new();

    for row in input.split('\n') {
        let mut light_spec = row.split('-');
        let id : i32 = light_spec.next().expect(&format!("Unexpected parse for row {row}")).parse().expect("Unexpected parse for light in row {row}");
        if !lights.contains_key(&id) {
            lights.insert(id,Light::new(id));
            
        }

        for connection in light_spec.next().expect(&format!("Unexpected parse for row {row}")).split(',') {
            let other_id : i32 = connection.parse().expect("Unexpected parse for light in connection {connection} in row {row}");
            
            {
                let light : &mut Light = lights.get_mut(&id).unwrap();
                light.add_neighbor(other_id);
            }

            if !lights.contains_key(&other_id) {
                lights.insert(other_id,Light::new(other_id));
            }

            {
                let other_light : &mut Light = lights.get_mut(&other_id).unwrap();
                other_light.add_neighbor(id);
            }
            }
        
    }

    let size = (lights.len() as f64).sqrt();

    let limit : i32 = (size / 2_f64).ceil() as i32;

    //grab an arbitrary corner
    let mut current_id : i32 = {lights.values().filter(|x| x.amount_of_neighbors() == 2).next().unwrap().id};
    let mut next_id : i32 = 0;

    // Initial run to create a base
    for number in 0..limit {

        let mut target  = 0;
        {
        let current = lights.get(&current_id).unwrap();
        for neighbor_id in current.neighbors.iter() {
            let neighbor = lights.get(&neighbor_id).unwrap();
            if neighbor.amount_of_neighbors() < 4 && !neighbor.visited {
                if number == 0 && next_id == 0 {
                    next_id = *neighbor_id;
                } else {
                    target = *neighbor_id;
                    break;
                }
            }
        }
        }

        {
            lights.get_mut(&current_id).unwrap().visited = true;
        }
        current_id = target;
    }

    current_id = next_id;

    for meta_number in 0..limit-1 {
        current_id = next_id;
        for number in 0..limit{
        let mut target  = 0;
        
        let current_neighbors = {lights.get(&current_id).unwrap().neighbors.iter().map(|x| *x).collect::<Vec<i32>>()};
        
        if number == 0 {

        {
        let current = lights.get(&current_id).unwrap();
        for neighbor_id in current.neighbors.iter() {
            let neighbor = lights.get(&neighbor_id).unwrap();
            if neighbor.amount_of_neighbors() < 4 && !neighbor.visited {
                next_id = *neighbor_id;
            }
        }
        }

        }
        
        for neighbor_id in current_neighbors.iter() {
            let visited = {lights.get(&neighbor_id).unwrap().visited};
            if has_neighbors_that_are_visited(&lights, neighbor_id) && !visited{
                target = *neighbor_id;
                break;
            }
        }
        

        {
            lights.get_mut(&current_id).unwrap().visited = true;
        }
        // While debugging I found that it not finding any elligible targets meant that it had found the center.
        // So a target of 0 means it's done, which it already would have been. Happy accident I guess.
        if target == 0 {
            break;
        }
        current_id = target;
    }
    }

    return format!("Center: {current_id}");
}

fn has_neighbors_that_are_visited (lights : &HashMap<i32,Light>,id : &i32) -> bool{
    let light : &Light = lights.get(&id).unwrap();

    let neighbors : Vec<&Light> = light.neighbors.iter().map(|x| lights.get(&x).unwrap()).collect();

    for neighbor in neighbors {
        if neighbor.visited {
            return true
        }
    }

    return false
}