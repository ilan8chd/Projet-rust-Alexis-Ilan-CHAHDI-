#[allow(unused_imports)]
use std::env; // get args
#[allow(unused_imports)]
use std::fs; // file system (write/read files, create dirs)
use std::io::Read;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use flate2::Compression;
use std::io::Write; 
use sha1::{Digest, Sha1};
use std::path::Path;

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    eprintln!("Logs from your program will appear here!");

    // Uncomment this block to pass the first stage
    let args: Vec<String> = env::args().collect();
    if args[1] == "init" { // create git repo
        fs::create_dir(".git").unwrap();
        fs::create_dir(".git/objects").unwrap();
        fs::create_dir(".git/refs").unwrap();
        fs::write(".git/HEAD", "ref: refs/heads/main\n").unwrap();
        println!("Initialized git directory")


    } else if args[1] == "cat-file" && args[2] == "-p" { // read the blob content  (/path/to/your_program.sh cat-file -p 3b18e512dba79e4c8300dd08aeb37f8e728b8dad)
        if args.len()<4{
            eprintln!("not enough arguments");
            return;
        }
        let sha = &args[3];
        let dir = &sha[0..2];
        let file = &sha[2..];

        let path = format!(".git/objects/{}/{}", dir, file);
        let compressed = fs::read(path).unwrap();

        // decompress zlib
        let mut decoder = ZlibDecoder::new(&compressed[..]);
        let mut decompressed = Vec::new();
        decoder.read_to_end(&mut decompressed).unwrap();

        // blob format  "blob <size>\0<content>"
        let null_index = decompressed.iter().position(|&b| b == 0).unwrap();
        let content = &decompressed[null_index + 1..];


        print!("{}", String::from_utf8_lossy(content));


    } else if args[1] == "hash-object" && args[2] == "-w" { // create a blob object (./your_program.sh hash-object -w test.txt)
        let filename = &args[3];
        let data = fs::read(filename).unwrap();

        let header = format!("blob {}\0", data.len());
        let mut store = header.as_bytes().to_vec();
        store.extend(&data);

        let hash = Sha1::digest(&store);
        let hash_hex = format!("{:x}", hash); // octets to hex string
        println!("{}", hash_hex);

        // compress and write
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(&store).unwrap();
        let compressed = encoder.finish().unwrap();

        let dir = &hash_hex[0..2];
        let file = &hash_hex[2..];
        fs::create_dir_all(format!(".git/objects/{}", dir)).unwrap();
        fs::write(format!(".git/objects/{}/{}", dir, file), &compressed).unwrap();


        
    } else if args[1] == "ls-tree" && args[2] == "--name-only"{ // ../../your_program.sh ls-tree --name-only 26bb3c88cdc7481f97078068df2e3a8765a16eaa
        if args.len() < 4 {
            eprintln!("not enough arguments");
            return;
        }
        
        let sha = &args[3];
        let dir = &sha[0..2];
        let file = &sha[2..];

        let path = format!(".git/objects/{}/{}", dir, file);
        let compressed = fs::read(path).unwrap();

        // decompress zlib
        let mut decoder = ZlibDecoder::new(&compressed[..]);
        let mut decompressed = Vec::new();
        decoder.read_to_end(&mut decompressed).unwrap();

        // tree format: "tree <size>\0<mode> <name>\0<20_byte_sha>..."
        let null_index = decompressed.iter().position(|&b| b == 0).unwrap();
        let mut data = &decompressed[null_index + 1..];

        let mut names = Vec::new();

        // parse tree entries
        while !data.is_empty() {
            // find the space separating mode from name
            let space_index = data.iter().position(|&b| b == b' ').unwrap();
            let _mode = &data[..space_index];
            data = &data[space_index + 1..];

            // find the null byte separating name from sha
            let null_index = data.iter().position(|&b| b == 0).unwrap();
            let name = String::from_utf8_lossy(&data[..null_index]);
            names.push(name.to_string());

            // skip the 20-byte SHA
            data = &data[null_index + 1 + 20..];
        }

        // entries are already sorted in the tree object
        for name in names {
            println!("{}", name);
        }
    
    

    } else if args[1] == "write-tree" {
        // Recursive function to write tree
        fn write_tree_recursive(dir_path: &str) -> Result<String, std::io::Error> {
            let path = Path::new(dir_path);
            let mut entries = Vec::new();
            
            // Read directory entries
            let mut dir_entries: Vec<_> = fs::read_dir(path)?
                .filter_map(|e| e.ok())
                .collect();
            
            // Sort entries by name (Git requirement)
            dir_entries.sort_by_key(|e| e.file_name());
            
            for entry in dir_entries {
                let entry_path = entry.path();
                let file_name = entry.file_name();
                let name = file_name.to_string_lossy();
                
                // Skip .git directory
                if name == ".git" {
                    continue;
                }
                
                let metadata = entry.metadata()?;
                
                if metadata.is_file() {
                    // Create blob for file
                    let data = fs::read(&entry_path)?;
                    
                    let header = format!("blob {}\0", data.len());
                    let mut store = header.as_bytes().to_vec();
                    store.extend(&data);
                    
                    let hash = Sha1::digest(&store);
                    let hash_hex = format!("{:x}", hash);
                    
                    // Compress and write blob
                    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
                    encoder.write_all(&store)?;
                    let compressed = encoder.finish()?;
                    
                    let dir = &hash_hex[0..2];
                    let file = &hash_hex[2..];
                    fs::create_dir_all(format!(".git/objects/{}", dir))?;
                    fs::write(format!(".git/objects/{}/{}", dir, file), &compressed)?;
                    
                    // Determine mode (100644 for regular file, 100755 for executable)
                    // 100644 : fichier normal (rw-r--r--)
                    // 100755 : fichier exécutable (rwxr-xr-x)
                    #[cfg(unix)]
                    let mode = {
                        use std::os::unix::fs::PermissionsExt;
                        let perms = metadata.permissions();
                        if perms.mode() & 0o111 != 0 {
                            "100755"
                        } else {
                            "100644"
                        }
                    };
                    
                    #[cfg(not(unix))]
                    let mode = "100644";
                    
                    // Convert hex SHA to bytes
                    let sha_bytes: Vec<u8> = (0..hash_hex.len())
                        .step_by(2)
                        .map(|i| u8::from_str_radix(&hash_hex[i..i + 2], 16).unwrap())
                        .collect();
                    
                    entries.push((mode.to_string(), name.to_string(), sha_bytes));
                    
                } else if metadata.is_dir() {
                    // Recursively create tree for subdirectory
                    let tree_sha = write_tree_recursive(&entry_path.to_string_lossy())?;
                    let mode = "40000";
                    
                    // Convert hex SHA to bytes
                    let sha_bytes: Vec<u8> = (0..tree_sha.len())
                        .step_by(2)
                        .map(|i| u8::from_str_radix(&tree_sha[i..i + 2], 16).unwrap())
                        .collect();
                    
                    entries.push((mode.to_string(), name.to_string(), sha_bytes));
                }
            }
            
            // Build tree object content
            let mut tree_content = Vec::new();
            
            for (mode, name, sha_bytes) in entries {
                // Format: <mode> <name>\0<20_byte_sha>
                tree_content.extend(mode.as_bytes());
                tree_content.push(b' ');
                tree_content.extend(name.as_bytes());
                tree_content.push(0); // null byte
                tree_content.extend(&sha_bytes);
            }
            
            // Create tree object with header
            let header = format!("tree {}\0", tree_content.len());
            let mut store = header.as_bytes().to_vec();
            store.extend(&tree_content);
            
            // Calculate SHA
            let hash = Sha1::digest(&store);
            let hash_hex = format!("{:x}", hash);
            
            // Compress and write
            let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
            encoder.write_all(&store)?;
            let compressed = encoder.finish()?;
            
            let dir = &hash_hex[0..2];
            let file = &hash_hex[2..];
            fs::create_dir_all(format!(".git/objects/{}", dir))?;
            fs::write(format!(".git/objects/{}/{}", dir, file), &compressed)?;
            
            Ok(hash_hex)
        }
        
        let tree_sha = write_tree_recursive(".").unwrap();
        println!("{}", tree_sha);

    } else {
        eprintln!("unknown command: {}", args[1]);
    }
}
