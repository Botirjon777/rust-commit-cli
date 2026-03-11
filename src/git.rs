use anyhow::{Result, anyhow};
use git2::{DiffFormat, DiffLine, DiffOptions, Repository};

pub fn get_staged_diff() -> Result<String> {
    let repo = Repository::open(".")?;
    
    let mut diff_options = DiffOptions::new();
    
    // Get the tree of the current HEAD
    let head = repo.head();
    let tree = match head {
        Ok(head) => {
            let commit = head.peel_to_commit()?;
            Some(commit.tree()?)
        }
        Err(_) => None, // Handle initial commit case
    };

    // Calculate diff between tree and index (staged changes)
    let diff = repo.diff_tree_to_index(tree.as_ref(), None, Some(&mut diff_options))?;

    let mut diff_content = String::new();
    diff.print(DiffFormat::Patch, |_delta, _hunk, line: DiffLine| {
        let origin = line.origin();
        match origin {
            '+' | '-' | ' ' => {
                diff_content.push(origin);
            }
            _ => {}
        }
        if let Ok(content) = std::str::from_utf8(line.content()) {
            diff_content.push_str(content);
        }
        true
    })?;

    if diff_content.is_empty() {
        return Err(anyhow!("No staged changes found. Please stage your changes first."));
    }

    Ok(diff_content)
}
