pub fn annotate(garden: &[&str]) -> Vec<String> {
    garden
        .iter()
        .enumerate()
        .map(|(x, line)| {
            line.bytes()
                .enumerate()
                .map(|(y, b)| {
                    if b == b'*' {
                        return "*".to_string();
                    }
                    let mut nb_flowers = 0;
                    for dx in -1..=1 {
                        if (x == 0 && dx == -1) || (x == garden.len() - 1 && dx == 1) {
                            continue;
                        }
                        for dy in -1..=1 {
                            if (dx == 0 && dy == 0)
                                || (y == 0 && dy == -1)
                                || (y == line.len() - 1 && dy == 1)
                            {
                                continue;
                            }
                            let x = (x as i32 + dx) as usize;
                            let y = (y as i32 + dy) as usize;
                            if garden[x].bytes().nth(y).map_or(false, |c| c == b'*') {
                                nb_flowers += 1;
                            }
                        }
                    }
                    if nb_flowers > 0 {
                        nb_flowers.to_string()
                    } else {
                        " ".to_string()
                    }
                })
                .collect()
        })
        .collect()
}
