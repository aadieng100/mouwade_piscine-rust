pub fn markdown_to_html(s: &str) -> String {
    let mut html_output = String::new();
    let lines: Vec<&str> = s.lines().collect();
    for line in lines {
        let trimmed = line.trim();
        if trimmed.starts_with("# ") {
            html_output.push_str(&format!("<h1>{}</h1>\n", parse_inline(&trimmed[2..].trim())));
        } else if trimmed.starts_with("## ") {
            html_output.push_str(&format!(" <h2>{}</h2>\n", parse_inline(&trimmed[3..].trim())));
        } else if trimmed.starts_with("### ") {
            html_output.push_str(&format!("<h3>{}</h3>\n", parse_inline(&trimmed[4..].trim())));
        } else if trimmed.starts_with("> ") {
            html_output.push_str(&format!("<blockquote>{}</blockquote>\n", parse_inline(&trimmed[2..].trim())));
        } else {
            html_output.push_str(&format!("{}\n", parse_inline(line)));
        }
    }
    html_output
}
fn parse_inline(text: &str) -> String {
    let mut result = String::new();
    let mut i = 0;
    let mut in_bold = false;
    let mut in_italic = false;
    
    while i < text.len() {
        if text[i..].starts_with("**") {
            if in_bold {
                result.push_str("</strong>");
            } else {
                result.push_str("<strong>");
            }
            in_bold = !in_bold;
            i += 2;
        } else if text[i..].starts_with("*") {
            if in_italic {
                result.push_str("</em>");
            } else {
                result.push_str("<em>");
            }
            in_italic = !in_italic;
            i += 1;
        } else {
            result.push(text.chars().nth(i).unwrap());
            i += 1;
        }
    }
    
    result
}