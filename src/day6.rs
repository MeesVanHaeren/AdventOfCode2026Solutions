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

struct Pin {
    light_id : i32,
    coordinates : (isize, isize)
}

const COORDINATE_1 : Pin = Pin { light_id : 1, coordinates: (47,30) };
const COORDINATE_2 : Pin = Pin { light_id : 2, coordinates: (29,59) };
const COORDINATE_3 : Pin = Pin { light_id : 3, coordinates: (56,35) };
const GOAL_LIGHT : i32 = 2026;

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

    let mut grid : Vec<Vec<i32>> = vec![Vec::new()];

    let size = (lights.len() as f64).sqrt() as i32;

    let middle : i32 = (size as f64 / 2_f64).floor() as i32;

    //grab an arbitrary corner
    let mut current_id : i32 = {lights.values().filter(|x| x.amount_of_neighbors() == 2).next().unwrap().id};
    let mut next_id : i32 = 0;

    // Initial run to create a base
    for number in 0..size {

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
            grid.last_mut().unwrap().push(current_id);
        }
        current_id = target;
    }

    current_id = next_id;

    for meta_number in 0..size-1 {
        current_id = next_id;
        grid.push(Vec::new());
        for number in 0..size{
        let mut target  = 0;
        
        let current_neighbors = {lights.get(&current_id).unwrap().neighbors.iter().map(|x| *x).collect::<Vec<i32>>()};
        
        if number == 0 {

        {
        for neighbor_id in current_neighbors.iter() {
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
            grid.last_mut().unwrap().push(current_id);
        }
        current_id = target;
    }
    }

    let mut goal_coordinates : (isize, isize) = (0,0);

    //try to mirror it once
    for _ in 0..2 {
    //try to rotate it 3 times
    for _ in 0..4 {
        // get the grid coordinate of of Pin 1
        let light_1 = get_coordinates_of_light(&grid, COORDINATE_1.light_id).unwrap();
        let light_2 = get_coordinates_of_light(&grid, COORDINATE_2.light_id).unwrap();
        let light_3 = get_coordinates_of_light(&grid, COORDINATE_3.light_id).unwrap();
        
        if (light_2.0 - light_1.0, light_2.1 - light_1.1) == (COORDINATE_2.coordinates.0 - COORDINATE_1.coordinates.0,COORDINATE_2.coordinates.1 - COORDINATE_1.coordinates.1){
            if (light_3.0 - light_1.0, light_3.1 - light_1.1) == (COORDINATE_3.coordinates.0 - COORDINATE_1.coordinates.0,COORDINATE_3.coordinates.1 - COORDINATE_1.coordinates.1){
                let goal_grid_coordinates = get_coordinates_of_light(&grid, GOAL_LIGHT).unwrap();
                goal_coordinates = (COORDINATE_1.coordinates.0 + (goal_grid_coordinates.0 - light_1.0),COORDINATE_1.coordinates.1 + (goal_grid_coordinates.1 - light_1.1));
                break;
            }
        }

        grid = rotate(&grid);
    }
    grid.iter_mut().for_each(|x| x.reverse());
}

    return format!("Center: {} Location of {}: {},{}", grid[middle as usize][middle as usize],GOAL_LIGHT,goal_coordinates.0,goal_coordinates.1);
}

fn has_neighbors_that_are_visited (lights : &HashMap<i32,Light>,id : &i32) -> bool{
    let light : &Light = lights.get(&id).unwrap();

    let neighbors : Vec<&Light> = light.neighbors.iter().map(|x| lights.get(&x).unwrap()).collect();

    for neighbor in neighbors {
        if neighbor.visited {return true}
    }

    return false
}

fn get_coordinates_of_light (light_grid : &Vec<Vec<i32>>, expected_light : i32) -> Option<(isize,isize)> {
    for row in 0..light_grid.len(){
        for column in 0..light_grid[row].len() {
            if light_grid[row][column] == expected_light {
                // I tried and tried and tried but this is the only way to get results that make sense and now I'm really disoriented so I'm just gonna roll with it. X is up and Y is down why not
                return Some((row as isize,column as isize))
            }
        }
    }
    None
}

fn rotate(grid : &Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let mut out : Vec<Vec<i32>> = grid.clone();
    for row in 0..grid.len() {
        for column in 0..grid.len() {
            out[column][row] = grid[row][column]; 
        }
    }
    out.iter_mut().for_each(|x| x.reverse());
    out
}