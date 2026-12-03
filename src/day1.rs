use crate::utils::file_reader::{get_input};

struct IdCounter {
    id : usize,
    amount : usize 
}

pub fn solve() -> String {
    let input : String = get_input("inputs/day1.txt");

    let mut id_counts : Vec<IdCounter> = vec![];
    let ids : Vec<usize> = input.split("\n").map(|x| x.parse().unwrap()).collect();

    for current_id in ids{
        match id_counts.iter_mut().find(|x| x.id == current_id) {
            Some(counter) => counter.amount += 1,
            None => {
                id_counts.push(IdCounter { id : current_id, amount : 0})
            }
        }
    }

    id_counts.sort_by(|a,b| a.amount.cmp(&b.amount));

    let least = (id_counts[0].id * id_counts[1].id * id_counts[2].id).to_string();

    id_counts.reverse();

    let most = (id_counts[0].id * id_counts[1].id * id_counts[2].id).to_string();

    return format!("most common: {} least common: {}", most, least)
}