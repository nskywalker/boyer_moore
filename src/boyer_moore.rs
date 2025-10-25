use std::{cell::RefCell, ops::Deref, rc::Rc};

static UTF_SIZE: usize = u16::MAX as usize;

pub fn search_full_scan(text: &str, mask: &str) -> Option<usize> {
    let text_len = text.chars().count();
    let mask_len = mask.chars().count();
    if text_len < mask_len {
        return None;
    }
    'outer: for t in 0..=text_len - mask_len {
        for (m, mt) in mask.chars().enumerate() {
            let ct = text.chars().nth(t + m).unwrap();
            if ct != mt {
                continue 'outer;
            }
        }
        return Some(t);
    }
    None
}

fn create_shift_suffix(mask: &str) -> Vec<usize> {
    let mut shift = Vec::with_capacity(UTF_SIZE);
    for _ in 0..shift.capacity() {
        shift.push(mask.chars().count());
    }
    for c in mask.chars() {
        shift[c as usize] = 1;
    }
    shift
}

pub fn search_bmh_suffix(text: &str, mask: &str) -> Option<usize> {
    let text_len = text.chars().count();
    let mask_len = mask.chars().count();
    if text_len < mask_len {
        return None;
    }
    let shift = create_shift_suffix(mask);
    let range_size = range_dynamic(0, text_len - mask_len + 1,  
        |x: usize|shift[text.chars().nth(x + mask_len - 1).unwrap() as usize]
    );
    'outer: for t in range_size {
        for (m, mt) in mask.char_indices().rev() {
            let ct = match text.chars().nth(t + m) {
                Some(c) => c,
                None => return None
            };
            if ct != mt {
                continue 'outer;
            }
        }
        return Some(t);
    }
    None
}

fn create_shift_prefix(mask: &str) -> Vec<usize> {
    let mut shift = Vec::with_capacity(UTF_SIZE);
    let mask_len = mask.chars().count();
    for _ in 0..shift.capacity() {
        shift.push(mask_len);
    }
    for (i, c) in mask.char_indices().take(mask_len - 1) {
        shift[c as usize] = mask_len - i - 1;
    }
    shift
}

fn range_dynamic<F>(start: usize, end: usize, step_fn: F) -> impl Iterator<Item = usize>
where F: Fn(usize) -> usize {
    let mut current = start;
    std::iter::from_fn(move || {
        if current < end {
            current += step_fn(current.clone());
            Some(current)
        } else {
            None
        }
    })
}

pub fn search_bmh_prefix(text: &str, mask: &str) -> Option<usize> { 
    let text_len = text.chars().count();
    let mask_len = mask.chars().count();
    if text_len < mask_len {
        return None;
    }
    let shift = create_shift_prefix(mask);
    let range_size = range_dynamic(0, text_len - mask_len + 1,  
        |x: usize|shift[text.chars().nth(x + mask_len - 1).unwrap() as usize]
    );
    'outer: for t in range_size {
        for (m, mt) in mask.char_indices().rev() {
            let ct = match text.chars().nth(t + m) {
                Some(c) => c,
                None => return None
            };
            if ct != mt {
                continue 'outer;
            }
        }
        return Some(t);
    }
    None
}

fn create_shift(mask: &str) -> Vec<usize> {
    let mut suffix = Vec::with_capacity(mask.len());
    suffix.push(1);
    for _ in 1..suffix.capacity() {
        suffix.push(mask.len());
    }
    for i in 1..mask.len() {
        for k in 1..mask.len() {
            let mut cnt = 0;
            for j in 0..i {
                if (j + k + 1) > mask.len() {
                    break;
                }
                let c1 = mask.chars().nth(mask.len() - 1 - j).unwrap();
                let c2 = mask.chars().nth(mask.len() - 1 - j - k).unwrap();
                if c1 != c2 {
                    break;
                }
                cnt += 1;
            }
            if cnt < i {
                if (k + cnt) == mask.len() {
                    suffix[i] = k;
                    break;
                } else {
                    continue;
                }
            }
            suffix[i] = k;
            break;
        }
    }
    suffix
}

pub fn search_bmh(text: &str, mask: &str) -> Option<usize> {
    let text_len = text.chars().count();
    let mask_len = mask.chars().count();
    if text_len < mask_len {
        return None;
    }
    let shift = create_shift(mask);
    let mm = Rc::new(RefCell::new(0));
    let range_size = range_dynamic(0, text_len - mask_len + 1,  
        |_|shift[mask_len - 1 - mm.borrow().deref()]
    );
    'outer: for t in range_size {
        for (m, cm) in mask.char_indices().rev() {
            *mm.borrow_mut() = m.clone();
            let ct = match text.chars().nth(t + m) {
                Some(c) => c,
                None => return None
            };
            if cm != ct {
                continue 'outer;
            }
        }
        return Some(t);
    }
    None
}