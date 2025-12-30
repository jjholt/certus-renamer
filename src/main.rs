use std::collections::HashSet;
use std::env;
use std::fs;
use std::fs::create_dir_all;
use std::fs::read_to_string;
use std::path::PathBuf;

use glob::glob;
use serde::Deserialize;
use serde::Serialize;

#[derive(Deserialize, Debug, Serialize, Clone, Copy)]
struct Flags<'a> {
    name: &'a str,
    specimen: Option<&'a str>,
    state: Option<&'a str>,
    #[serde(default)]
    digitisation: bool,
    side: Option<&'a str>,
}

impl<'a> Flags<'a> {
    pub fn to_path(&self) -> PathBuf {
        let specimen = self.specimen.unwrap();
        let side = self.side.unwrap();
        let parent = specimen.to_string() + "_" + side;

        if self.digitisation {
            PathBuf::from(parent.clone())
                .join("digitisation")
                .join(self.name)
        } else {
            let state = self.state.unwrap();
            PathBuf::from(parent.clone()).join(state).join(self.name)
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args();
    args.next(); // name
    let filename = if let Some(path) = args.next(){
        path
    } else {
        let mut files = fs::read_dir(".")?
            .map(|res| res.map(|e| e.path()))
            .filter_map(Result::ok)
            .filter(|f| {
                matches!( f.extension().and_then(|s| s.to_str()), Some("yml" | "yaml"))
            });
        let file = files.next().ok_or("Could not find a yaml file for the test list")?;
        if files.next().is_some() {
            return Err("Unable to automatically determine the test list. Specify the path".into());
        }
        file.to_string_lossy().to_string()
    };
    let file = read_to_string(filename)?;
    let yml: Vec<Flags> = serde_yaml::from_str(&file)?;

    let populated = populate(yml)?;

    let _ = mkdirs(&populated)?;

    let mut paths: Vec<PathBuf> = find_csv_files("**/*.csv")?
        .into_iter()
        .filter(|f| !f.to_string_lossy().contains("3d.csv")).collect();
    println!("{:#?}", paths);
    paths.sort();

    let _ = paths.iter().zip(populated).try_for_each(|(origin, flag)| {
        let mut destination = flag.to_path();
        destination.set_extension("csv");
        let _ = fs::copy(origin, &destination);
        Ok::<(), Box<dyn std::error::Error>>(())
    });

    println!("Finished copying all files");
    Ok(())
}

fn find_csv_files(pattern: &str) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
    Ok(glob(pattern)
        .expect("failed to read glob pattern")
        .map(|f| f.unwrap())
        .collect())
}

fn populate<'a>(mut flags: Vec<Flags<'a>>) -> Result<Vec<Flags<'a>>, Box<dyn std::error::Error>> {
    let mut current_specimen = None;
    let mut current_state = None;
    let mut current_side = None;

    for flag in &mut flags {
        if flag.state.is_none() & current_state.is_none() & !flag.digitisation {
            eprintln!(
                "Could not determine specimen state for:\n{}",
                serde_yaml::to_string(&flag).unwrap()
            );
            std::process::exit(1);
        }
        flag.state = flag.state.or(current_state);
        current_state = flag.state;

        flag.specimen = flag.specimen.or(current_specimen);
        current_specimen = flag.specimen;

        flag.side = flag.side.or(current_side);
        current_side = flag.side;
    }

    Ok(flags)
}

fn mkdirs(flags: &[Flags]) -> Result<(), std::io::Error> {
    let specimens = flags
        .iter()
        .filter_map(|f| f.specimen)
        .collect::<HashSet<_>>();
    let states = flags.iter().filter_map(|f| f.state).collect::<HashSet<_>>();

    for specimen in specimens {
        let side = flags
            .iter()
            .find(|f| f.specimen == Some(specimen))
            .and_then(|f| f.side)
            .expect(&format!(
                "Unable to determine specimen {}'s sidedness",
                specimen
            ));

        let parent = specimen.to_string() + "_" + side;

        for state in &states {
            let path_digitisation = PathBuf::from(parent.clone()).join("digitisation");
            let path_state = PathBuf::from(parent.clone()).join(state);

            create_dir_all(path_digitisation)?;
            create_dir_all(path_state)?;
        }
    }

    Ok(())
}
