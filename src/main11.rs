// My whole idea on this project will be that i will pick most of the functionality of riggrep which
//  are mostly used.
// I will add my own functionalities which can be more helpful for the projects and codebases in this ai era.
// for example this will be able to give you a complete stats of how many files, folders, sub folders,tree
// and also token count, and emojis and some features like which can remove all emojis and everything.
// more features you can suggest


// Ok(Metadata { file_type: FileType { is_file: false, is_dir: true, is_symlink: false, .. }, 
// permissions: Permissions(FilePermissions { mode: 0o040755 (drwxr-xr-x) }), len: 96,
// modified: SystemTime { tv_sec: 1765645788, tv_nsec: 275890180 },
// accessed: SystemTime { tv_sec: 1765645789, tv_nsec: 631241077 },
// created: SystemTime { tv_sec: 1765645788, tv_nsec: 275842175 }, .. })

// TODO: implement Most Frequent Word LENGTH and "Most Repeated Word" (Finding the string "apple" appears 5 times) using hashmaps.


use std::fs;
use std::path::Path;



#[derive(Debug)]
struct TextStats {
    words_count: usize,
    char_count: usize,
    char_count_without_space: usize,
    special_char_count: usize,
    punctuation_count: usize,
    sentence_count:usize,
    paragraph_count: usize,
    longest_word_len: usize,
    longest_word: String,
    shortest_word_len:usize,
    shortest_word:String,
    average_word_length:usize,
    comment_lines:usize,
    // AI ERA FEATURE:
    estimated_tokens: usize, 
}


fn file_path(){
    let s= Path::new("./main.rs");
    println!("{:?}",fs::metadata(s));

}

// Helper: Paragraphs are blocks of text separated by empty lines
fn find_paragraph_count(content: &str) -> usize {
    if content.is_empty() {
        return 0;
    }
    // Split by double newline, filter out empty strings (caused by triple newlines)
    content.split("\n\n").filter(|p| !p.trim().is_empty()).count()
}

fn find_longest_word(content: &str) -> (usize,&str){
    let longest_word= content.split_whitespace().max_by_key(|word|word.len()).unwrap_or("");
    (longest_word.len(),longest_word)
}

fn find_shortest_word(content: &str) -> (usize,&str){
    let shortest_word= content.split_whitespace().min_by_key(|word| word.len()).unwrap_or("");

    (shortest_word.len(),shortest_word)
}

fn count_comments_line(content: &str)-> usize{

    content.lines().filter(|line| {line.trim().starts_with("//")}).count()
}

fn analyze_text(content: &str) -> TextStats {
    let mut char_count = 0;
    let mut char_count_without_space = 0;
    let mut words_count = 0;
    let mut special_char_count = 0;
    let mut punctuation_count = 0;
    let mut sentence_count = 0;
    let mut inside_word = false;

    
    let (longest_word_len, longest_word) = find_longest_word(content);
    let paragraph_count = find_paragraph_count(content);
    let comment_lines=count_comments_line(content);
    let (shortest_word_len,shortest_word)= find_shortest_word(content);

    

    
    for c in content.chars() {
        char_count += 1;

        
        if !c.is_whitespace() {
            char_count_without_space += 1;
        }

        if !c.is_ascii() {
            special_char_count += 1;
        }

        if c.is_ascii_punctuation() {
            punctuation_count += 1;
        }

        if c == '.' || c == '!' || c == '?' {
        sentence_count += 1;
        }
        
        if c.is_whitespace() {
            inside_word = false;
        } else {
            if !inside_word {
                words_count += 1;
                inside_word = true;
            }
        }
    }

    
    let estimated_tokens = char_count / 4;
    let average_word_length=char_count_without_space/words_count;

    TextStats {
        words_count,
        char_count,
        char_count_without_space,
        special_char_count,
        punctuation_count,
        sentence_count,
        paragraph_count,
        longest_word_len,
        longest_word: longest_word.to_string(),
        shortest_word_len,
        shortest_word: shortest_word.to_string(),
        average_word_length,
        comment_lines,
        estimated_tokens,
    }
}





// 1. The Crawler Function
fn process_path(path: &Path, depth: usize) {
    // A. Handle Errors Gracefully (e.g., Permission Denied)
    let metadata = match fs::metadata(path) {
        Ok(m) => m,
        Err(_) => return, // Skip files we can't read
    };

    // B. Visual Indentation (Tree View)
    let indent = "  ".repeat(depth);
    
    // C. Check: File or Directory?
    if metadata.is_dir() {
        // Print Folder Name
        println!("{}📂 {:?}", indent, path.file_name().unwrap_or_default());
        
        // RECURSION: Go deeper!
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries {
                if let Ok(entry) = entry {
                    process_path(&entry.path(), depth + 1);
                }
            }
        }
    } else {
        // It's a FILE
        let file_name = path.file_name().unwrap_or_default();
        println!("{}📄 {:?}", indent, file_name);

        // D. INTEGRATION POINT: Run your engine!
        // We only want to analyze text files, not binaries/images
        // Simple check: does it likely contain text?
        // For v1, we try to read it. If it fails (binary), we skip.
        if let Ok(content) = fs::read_to_string(path) {
            let stats = analyze_text(&content);
            // Print a mini-summary next to the file
            println!("{}   └── 📊 Tokens: {} | Words: {} | Emojis: {}", 
                indent, stats.estimated_tokens, stats.words_count, stats.special_char_count);
        }
    }
}

fn main() {
    // 2. CLI Argument Parsing
    // let args: Vec<String> = env::args().collect();
    
    // Default to current directory "." if no arg provided
    // let target_dir = if args.len() > 1 {
    //     &args[1]
    // } else {
    //     "."
    // };

    // println!("🚀 Starting DeepScan on: {}", target_dir);
    process_path(Path::new("."), 0);
}

// fn main() {
    
//     let paragraph = String::from("This is the first paragraph.\n\nThis is the second paragraph with emojis 🔥.\n\nAnd a third one ☝️ \n //this is a comment. ");

//     // println!("{:#?}", analyze_text(&paragraph));
//     file_path();    
// }