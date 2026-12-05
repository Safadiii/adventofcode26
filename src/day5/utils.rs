#[derive(Debug, Clone)]
pub enum Actions {
    append(u32),
    multiply(u32),
    divide(u32),
    replace(u32, u32),
    oct,
    bksp,
}

pub fn map_input_actions(input: String) -> Vec<Actions> {
    let mut actions = Vec::new();

    let content = input.split_whitespace().into_iter();

    for item in content.map(|str| String::from(str)) {
        if item.contains("oct") {
            actions.push(Actions::oct);
            continue;
        } else if item.contains("bksp") {
            actions.push(Actions::bksp);
            continue;
        }
        if let Some((a_str, b_str)) = item.trim_matches(['[', ']']).split_once("->") {
            if let (Ok(a), Ok(b)) = (a_str.trim().parse::<u32>(), b_str.trim().parse::<u32>()) {
                actions.push(Actions::replace(a, b))
            }
        }
        if let Some(a_str) = item.strip_prefix("[*").and_then(|s| s.strip_suffix(']')) {
            if let Ok(a) = a_str.trim().parse::<u32>() {
                actions.push(Actions::multiply(a));
            }
        }
        if let Some(a_str) = item.strip_prefix("[/").and_then(|s| s.strip_suffix(']')) {
            if let Ok(a) = a_str.trim().parse::<u32>() {
                actions.push(Actions::divide(a));
            }
        }
        if let Some(a_str) = item.strip_prefix("[").and_then(|s| s.strip_suffix(']')) {
            if let Ok(a) = a_str.trim().parse::<u32>() {
                actions.push(Actions::append(a));
            }
        }
    }   
    actions
}

pub fn apply_actions(action: &Actions, mut curr_value: u32) -> u32 {
    match *action {
        Actions::append(a) => {
            if curr_value == 0 {
                curr_value = a;
            } else {
                let mut value = curr_value.to_string();
                value.push_str(&a.to_string());
                curr_value = value.parse().unwrap();
            }
        },
        Actions::multiply(a) => {
            curr_value *= a;
        },
        Actions::divide(a) => {
            curr_value /= a;
        },
        Actions::replace(a, b) => {
            curr_value = curr_value.to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap();
        },
        Actions::oct => {
            curr_value = format!("{:o}", curr_value)
                .parse()
                .unwrap();
        },
        Actions::bksp => {
            curr_value /= 10;
        }
    }

    curr_value
}




pub fn apply_actions_modified(action: &Actions, mut curr_value: u32) -> u32 {
    let old_value = curr_value;
    match *action {
        Actions::append(a) => {
            if curr_value == 0 {
                curr_value = a;
            } else {
                let mut value = curr_value.to_string();
                value.push_str(&a.to_string());
                curr_value = value.parse().unwrap();
            }
        },
        Actions::multiply(a) => {
            curr_value *= a;
        },
        Actions::divide(a) => {
            curr_value /= a;
        },
        Actions::replace(a, b) => {
            curr_value = curr_value.to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap();
        },
        Actions::oct => {
            curr_value = format!("{:o}", curr_value)
                .parse()
                .unwrap();
        },
        Actions::bksp => {
            curr_value /= 10;
        }
    }
    if curr_value > 9999 {
      return old_value
    } 
    curr_value
}
