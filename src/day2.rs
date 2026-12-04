use std::cmp::Ordering;

// Notes!!

// The series of waypoints looks sus to me. Like why are we talking in strings here and not numbers?
// R is 0, O is 1, Y is 2, G is 3 etc etc.
// That would mean that traveling from 0 to 3 is... 3? And traveling from 3 to 0(7) is 4? So like, you subtract the current position from
// The second position??? That sounds dumb? Like genuinely why not just view this as numbers?
// Being a smartass tends to punish you in part 2, but this is so obvious that I might as well.

// I don't know why this one fucked me up so much, it mostly had to do with rust errors again.


pub fn solve(input : String) -> String {
    println!("sorted, the input is: {}" ,sort_waypoints(&input));
        format!("Distance traveled as-is : {} Optimal distance traveled : {}",give_route_distance(&input),give_route_distance(&sort_waypoints(&input)))
    }
    
    fn give_route_distance(input : &String) -> String {
    let mut current_waypoint_index : usize = 0;
    let mut distance_traveled : usize = 0;
    
    for waypoint in input.chars(){
        let waypoint_index = give_waypoint_index(&waypoint);
    
        distance_traveled += give_distance(&current_waypoint_index,&waypoint_index);
    
        current_waypoint_index = waypoint_index;
    }
    
    distance_traveled.to_string()
    }

    fn sort_waypoints (input : &String) -> String {
        // let mut waypoint_frequency : HashMap<char, usize> = HashMap::new();

        // Clean way to get a count of things, remember this
        //----------------------------------------------------
        // for waypoint in input.chars(){
        //     match waypoint_frequency.get_mut(&waypoint) {
        //         Some(count) => *count += 1,
        //         None => {waypoint_frequency.insert(waypoint,0);},
        // }}

        let mut working_waypoints : Vec<usize>= input.chars().map(|x| give_waypoint_index(&x)).collect();
        let mut current_waypoint : usize = 0;
        let mut out : Vec<char> = working_waypoints.iter().map(|x|ungive_waypoint_index(x)).collect();
        
        for waypoint in out.iter_mut() {
            working_waypoints.sort_by(|a,b| give_distance(&current_waypoint, a).cmp(&give_distance(&current_waypoint, b)));
            let new_waypoint = working_waypoints.pop().unwrap();
            current_waypoint = new_waypoint;
            *waypoint = ungive_waypoint_index(&new_waypoint);
        }

        out.iter().collect()
        }

    fn give_waypoint_index(waypoint : &char) -> usize {
        match waypoint {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Unknown waypoint \"{}'\" in input!", waypoint),
        }
    }

    fn ungive_waypoint_index(waypoint_index : &usize) -> char {
        match waypoint_index {
            0 => 'r',
            1 => 'o',
            2 => 'y',
            3 => 'g',
            4 => 'b',
            5 => 'v',
            _ => panic!("Unknown waypoint index \"{}'\" in transalted index...?", waypoint_index),
        }
    }

    fn give_distance(source: &usize, destination: &usize) -> usize {
        match source.cmp(&destination){
            Ordering::Less => destination - source,
            Ordering::Equal => 6,
            Ordering::Greater => (destination + 6) - source,
        }
    }