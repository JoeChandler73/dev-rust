pub struct Parenthesis;

impl Parenthesis {
    pub fn is_valid(s: &str) -> bool {
        if s.len() % 2 != 0 {
            return false;
        }

        let mut stack: Vec<char> = Vec::new();
        for c in s.chars() {
            if c == '(' || c == '[' || c == '{' {
                stack.push(c);
            } else {
                if stack.len() == 0 {
                    return false;
                }

                let token = stack.pop();

                if token == Some('(') && c != ')' {
                    return false;
                } else if token == Some('[') && c != ']' {
                    return false;
                } else if token == Some('{') && c != '}' {
                    return false;
                }
            }
        }

        return stack.len() == 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        assert_eq!(Parenthesis::is_valid("()"), true);
    }

    #[test]
    fn test_2() {
        assert_eq!(Parenthesis::is_valid("()[]{}"), true);
    }

    #[test]
    fn test_3() {
        assert_eq!(Parenthesis::is_valid("(]"), false);
    }

    #[test]
    fn test_4() {
        assert_eq!(Parenthesis::is_valid("([])"), true);
    }

    #[test]
    fn test_5() {
        assert_eq!(Parenthesis::is_valid("([)]"), false);
    }
}
