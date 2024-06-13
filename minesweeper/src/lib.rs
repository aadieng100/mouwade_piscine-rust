pub fn solve_board(minefield: &[&str]) -> Vec<String> {
    let rows = minefield.len();
    if rows == 0 {
        return vec![];
    }
    
    let cols = minefield[0].len();
    if cols == 0 {
        return vec![String::new(); rows];
    }
    
    let mut result = vec![vec!['0'; cols]; rows];
    
    for r in 0..rows {
        for c in 0..cols {
            if minefield[r].as_bytes()[c] == b'*' {
                result[r][c] = '*';
                continue;
            }
            
            let mut count = 0;
            for dr in -1..=1 {
                for dc in -1..=1 {
                    if dr == 0 && dc == 0 {
                        continue;
                    }
                    let nr = r as isize + dr;
                    let nc = c as isize + dc;
                    if nr >= 0 && nr < rows as isize && nc >= 0 && nc < cols as isize {
                        if minefield[nr as usize].as_bytes()[nc as usize] == b'*' {
                            count += 1;
                        }
                    }
                }
            }
            result[r][c] = (count + b'0') as char;
        }
    }
    
    result.into_iter().map(|row| row.into_iter().collect()).collect()
}
