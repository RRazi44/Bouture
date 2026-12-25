//! Dossier d'exemple : une même lettre associative, recopiée au fil des semaines.
use std::fs::{self, File, FileTimes};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const INTRO: &str = "Projet de jardin partagé de la rue des Tilleuls\n\n\
Notre association souhaite transformer la friche située derrière l'école en jardin ouvert à tous les habitants.\n\
Le terrain mesure environ six cents mètres carrés et reçoit le soleil toute la matinée.\n";
const PLOTS: &str = "Vingt parcelles seront attribuées par tirage au sort au mois de mars.\n";
const PLOTS_NEW: &str = "Vingt-quatre parcelles seront attribuées par tirage au sort au mois de mars.\n";
const WATER: &str = "Un récupérateur d'eau de pluie de trois mille litres couvrira les besoins de l'été.\n";
const SCHOOL: &str = "Les classes de CE1 et CE2 viendront jardiner chaque mardi après-midi avec leurs enseignants.\n";
const BUDGET: &str = "Le budget de départ s'élève à 4 200 euros, dont la moitié est déjà réunie.\n";
const BUDGET_NEW: &str = "Le budget de départ s'élève à 4 850 euros, dont la moitié est déjà réunie.\n";
const BEES: &str = "Une apicultrice du quartier propose d'installer deux ruches au fond du terrain.\n\
Elle prendra en charge l'entretien et offrira une partie de la récolte à la fête des voisins.\n";
const TOOLS: &str = "La quincaillerie Morel prête les outils pendant toute la première année.\n";
const END: &str = "Nous espérons ouvrir le jardin au public le premier samedi de mai.\n";
const THANKS: &str = "Merci à la mairie pour son soutien depuis le début du projet.\n";

const RECIPE: &str = "Soupe de courge de mamie\n\n\
Couper la courge en gros morceaux et la faire revenir dix minutes avec deux oignons.\n\
Couvrir d'eau, ajouter une feuille de laurier et laisser cuire une demi-heure à feu doux.\n";
const SECRET: &str = "Le secret : une cuillère de beurre de cacahuète juste avant de mixer.\n";
const SERVE: &str = "Servir très chaud avec quelques noisettes grillées et du pain de seigle.\n";

/// Crée l'exemple dans un nouveau dossier temporaire.
pub fn create() -> io::Result<PathBuf> {
    let stamp = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    let root = std::env::temp_dir().join(format!("Bouture-exemple-{stamp}"));
    write_into(&root)?;
    Ok(root)
}

pub fn write_into(root: &Path) -> io::Result<()> {
    let files: [(&str, u64, String); 9] = [
        ("jardin_partagé.txt", 64, [INTRO, PLOTS, BUDGET, END].concat()),
        ("jardin_partagé_v2.txt", 51, [INTRO, PLOTS, WATER, BUDGET, END].concat()),
        ("jardin_partagé_v2 - Copie.txt", 50, [INTRO, PLOTS, WATER, BUDGET, END].concat()),
        ("Clé USB/jardin_partagé_v2_ruches.txt", 43, [INTRO, PLOTS, WATER, BUDGET, BEES, END].concat()),
        ("jardin_partagé_v3.txt", 37, [INTRO, PLOTS, WATER, SCHOOL, BUDGET, END].concat()),
        ("jardin_partagé_v3_outils.txt", 24, [INTRO, PLOTS, WATER, SCHOOL, BUDGET, TOOLS, END].concat()),
        ("jardin_partagé_FINAL.txt", 9, [INTRO, PLOTS_NEW, WATER, SCHOOL, BUDGET_NEW, END, THANKS].concat()),
        ("Recettes/soupe de courge.txt", 400, [RECIPE, SECRET, SERVE].concat()),
        ("Recettes/soupe de courge (1).txt", 30, [RECIPE, SERVE].concat()),
    ];
    for (name, days, text) in files {
        let path = root.join(name);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(&path, text)?;
        let when = SystemTime::now() - Duration::from_secs(days * 86_400);
        File::options().write(true).open(&path)?.set_times(FileTimes::new().set_modified(when))?;
    }
    Ok(())
}
