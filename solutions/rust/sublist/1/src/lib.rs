#[derive(Debug, PartialEq, Eq)]
pub enum Comparison {
    Equal,
    Sublist,
    Superlist,
    Unequal,
}

pub fn sublist(first_list: &[i32], second_list: &[i32]) -> Comparison {
    if first_list == second_list {
        Comparison::Equal
    } else if is_parent(first_list, second_list) {
        Comparison::Superlist
    } else if is_parent(second_list, first_list) {
        Comparison::Sublist
    } else {
        Comparison::Unequal
    }
}

fn is_parent(parent_list: &[i32], child_list: &[i32]) -> bool {
    if parent_list.len() < child_list.len() {
        return false;
    }
    if child_list.len() == 0 {
        return true;
    }
    parent_list
        .windows(child_list.len())
        .any(|window| window == child_list)
}
