//  print counting till n
// base case is when the number reaches n stop
// recursive step everytime call the function untill it reaches the number n

// 1 2 3 4 5 6 7 8 9 10

use std::fmt::Error;
use std::{fs, path};
use std::path::Path;

// A "Recursive Data Type"
enum Item {
    File,                // A single file
    Folder(Vec<Item>),   // A folder containing a list of Items
}


fn count_back(n:usize){
    let i =1;

    if i==n{
        println!("{}",n);
        return
    } else{
        println!("{}",n);
        count_back(n-1);
    }
}

fn count_up_magic(n: usize) {
    // 1. Base Case
    if n == 0 {
        return;
    }

    // 2. RECURSIVE STEP (Do this FIRST)
    count_up_magic(n - 1);
    
    // 3. THE WORK (Do this AFTER the function returns)
    println!("{}", n);
}


// It should return the sum of all numbers from 1 to n.

// 1 2 3 4 5 = 15
// 6 7 8 9 10 = 40
fn sum_up(n:usize)->usize{

    // base case
    if n==0{
        return n;
    }else{
       return n + sum_up(n-1);
        
    }

}

fn factorial(n:usize)->usize{
    
    if n==0{
        return 1;
    }else{
        return n * factorial(n-1);
    }

    
}


//  [10,20,30] -> 60
fn sum_array(arr: &[i32]) -> i32 {
    // 1. Base Case: If the array is empty, the sum is 0.
    if arr.len()==0{
        return 0;
    }else{
        return arr[0] + sum_array(&arr[1..]);
       
    }
}

// 0 1 1 2 3 5 8 13 21 34 55
fn fib(n:usize)->usize{
    if n==0{
        return 0;
    }else if n==1{
        return 1;
    } else{
        return fib(n-1) + fib(n-2);
    };
}



// // Takes a Path and a "Depth" (how many folders deep we are)
// fn process_path(path: &Path, depth: usize) {
//     // 1. Get Metadata. Handle the error safely (use match or if let)
//     // HINT: fs::metadata(path)
    // let metadata = match fs::metadata(path) {
    //     Ok(m) => m,
    //     Err(_) => return, // If we can't read it, just skip it.
    // };

//     // 2. Create indentation (visual helper)
//     let indent = "  ".repeat(depth);

//     // 3. Check if it is a directory
//     if metadata.is_dir() {
//         // TODO A: Print the folder name.
//         // Hint: path.file_name() gives you the name. 
//         // Note: It returns Option<&OsStr>, so you might need .unwrap_or_default()
        
//         println!("{}📂 {:?}", indent, /* YOUR CODE HERE */);

//         // TODO B: Read the directory and recurse
//         // Hint: fs::read_dir(path) returns a Result<ReadDir>.
//         // Loop through it. For each entry, get entry.path() and call process_path().
        
//     } else {
//         // It is a file
//         // TODO C: Print the file name
//         println!("{}📄 {:?}", indent, /* YOUR CODE HERE */);
        
//         // (We will add the text analysis engine here in the next step)
//     }
// }



// here i am building the tree system 

// i am using read_dir which provides me with Result -> Result consist of entries or error it looks like "Result<DirEntry, Error>"
// if let Ok is used to filter onlt data it avoid Error

fn raw_tree(path:&Path,depth:usize){

    let metadata = match fs::metadata(path) {
        Ok(m)=>m,
        Err(_) => return,
    };

    let file_name = path.file_name().unwrap_or_default().display();
    
    let indentation = " ".repeat(depth);

    if metadata.is_dir(){
        println!(" {} {} ",indentation,file_name);
    }else {
        println!(" {}  {} ",indentation,file_name);
    }

    if metadata.is_dir() {

        let ent = fs::read_dir(path);

        println!("this is readDir {:?}",ent);

        if let Ok(entries) = fs::read_dir(path){

        for entry in entries{
            if let Ok(entry)= entry{
                let new_path = entry.path();
                raw_tree(&new_path,depth+1);
                
            }
            
        }

    }
    }

    
}



// To draw those vertical lines │ that connect a parent to its last grandchild, simple depth (numbers) isn't enough. we need to pass down a Drawing Prefix (String).

// Visual Logic
// The T-Shape (├──): Used for a file in the middle.
// The L-Shape (└──): Used only for the last file in a folder.
// The Vertical Bar (│): Passed down to children only if the parent is not finished yet.

// we need to stop using depth instead use prefix:string to accomodate these "shapes", also We need to Collect the files into a Vector first. Why? Because we need to know the Total Count so we can identify the last item.

struct Counter {
    file_count:usize,
    dir_count:usize
}

fn draw_tree(path:&Path, prefix:&str, mut counter: &mut Counter){

    let metadata = match fs::metadata(path){
        Ok(m)=> m,
        Err(_) => return
    };

    if metadata.is_dir(){
        counter.dir_count+=1;
    }else{
        counter.file_count+=1;
    }

    // println!("{}    ",path.file_name().unwrap_or_default().to_string_lossy());

    if metadata.is_dir(){
        let entries_result = fs::read_dir(path);

        if let Ok(dir_entry)= entries_result{
            let entries:Vec<_> = dir_entry.filter_map(|e| e.ok()).collect();

            let count = entries.len();

            for (i,entry) in entries.iter().enumerate(){

                let is_last = i==count-1;
                let connector = if is_last { "└── " } else { "├── " };


                println!("{}{}{}",prefix,connector,entry.file_name().to_string_lossy());
                
                let child_prefix = if is_last {
                    "    " // 4 spaces
                } else {
                    "│   " // Bar + 3 spaces
                };
                
                // Combine current prefix with the new child requirement
                let new_prefix = format!("{}{}", prefix, child_prefix);

                
                // if entry.file_type().unwrap().is_dir() {
                //     draw_tree(&entry.path(), &new_prefix,counter);
                // }
                draw_tree(&entry.path(), &new_prefix, counter);

            }
        }
    }
}


// fn draw_tree(path: &Path, prefix: &str) {
    
//     let metadata = match fs::metadata(path) {
//         Ok(m) => m,
//         Err(_) => return
//     };
    

//     if metadata.is_dir() {
//         let entries_result = fs::read_dir(path);
        
//         if let Ok(dir_iter) = entries_result {
//             // Flatten errors and collect valid entries into a Vector
//             let entries: Vec<_> = dir_iter.filter_map(|e| e.ok()).collect();
//             let count = entries.len();

//             // B. LOOP WITH INDEX
//             for (index, entry) in entries.iter().enumerate() {
                
//                 // C. CHECK: Are we the last one?
//                 let is_last = index == count - 1;

//                 // D. DETERMINE SYMBOLS
//                 let connector = if is_last { "└── " } else { "├── " };
                
//                 // E. PRINT
//                 // "prefix" is the history from parents (e.g., "│   │   ")
//                 // "connector" is for this specific item (e.g., "├── ")
//                 let name = entry.file_name().to_string_lossy();
//                 println!("{}{}{}", prefix, connector, entry.file_name().to_string_lossy());

//                 // F. PREPARE FOR NEXT LEVEL (Recursion)
//                 // If we are last, our children don't need a vertical bar from us.
//                 // If we are NOT last, our children need a vertical bar "│   " to connect our siblings.
                // let child_prefix = if is_last {
                //     "    " // 4 spaces
                // } else {
                //     "│   " // Bar + 3 spaces
                // };
                
                // // Combine current prefix with the new child requirement
                // let new_prefix = format!("{}{}", prefix, child_prefix);

                // // G. RECURSE
                // if entry.file_type().unwrap().is_dir() {
                //     draw_tree(&entry.path(), &new_prefix);
                // }
//             }
//         }
//     }
// }





fn main (){
    let arr=[10,20,30,40,50];
    let mut stats = Counter{file_count:0, dir_count:0};
    // count(10);
    // countdown(10, 1);
    // count_up_magic(10);

    // println!("{}",sum_up(10));
    // println!("{}",factorial(14));
    // println!("{}",sum_array(&arr));
    // println!("{}",fib(6));
    draw_tree(Path::new("/Users/nishantattrey/Documents/work/rust/minigrep"),"",&mut stats);

    println!(" {} directories, {} files",stats.dir_count,stats.file_count);
    // raw_tree(Path::new("/Users/nishantattrey/Documents/work/rust/minigrep"),0);
}