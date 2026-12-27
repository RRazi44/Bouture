<div align="center">

<img src="assets/logo.png" width="120" alt="Logo de Bouture : une fleur dont une feuille est une page">

# Bouture

**Dix copies du même document. Laquelle peut partir ?**

[![Tests](https://github.com/RRazi44/Bouture/actions/workflows/ci.yml/badge.svg)](https://github.com/RRazi44/Bouture/actions/workflows/ci.yml)
[![Version](https://img.shields.io/github/v/release/RRazi44/Bouture?label=version&color=2B7357)](https://github.com/RRazi44/Bouture/releases/latest)
[![Licence MIT](https://img.shields.io/badge/licence-MIT-E27A9F)](LICENSE)

### [Télécharger pour Windows](https://github.com/RRazi44/Bouture/releases/latest/download/Bouture-Setup.exe)

[Voir le site](https://rrazi44.github.io/Bouture/)

Windows 10 ou 11, 64 bits. 3 Mo, sans droits d'administrateur.

<img src="docs/images/apercu.png" width="900" alt="Sept copies d'un document dessinées comme une plante, avec à droite le texte que la copie choisie est seule à contenir">

</div>

## Le problème

`rapport_v2`, `rapport_final`, `rapport_final (1)`… On garde tout, de peur d'effacer la seule copie qui contient
un bon paragraphe. Bouture lit un dossier et montre ce que l'on perdrait vraiment.

## Ce que fait Bouture

- **Retrouver les copies** d'un même texte, même renommées ou enregistrées dans un autre format.
- **Dessiner leur filiation** comme une plante : la plus ancienne sort du pot, la plus récente est en haut.
- **Montrer le texte unique** : pour chaque copie, les passages qui n'existent dans aucune autre.
- **Trier sans perdre** : seules partent à la corbeille les copies dont tout le contenu lu existe ailleurs.
- **Rassembler les oublis** : un fichier texte réunit ce que la copie la plus récente ne contient pas.

| Sur la plante | Signification |
|---|---|
| Fleur | contient du texte introuvable ailleurs |
| Bouton | dit la même chose autrement |
| Feuilles | rien à perdre |

Tout se passe sur votre ordinateur : Bouture n'envoie rien sur Internet.

## Installer

1. [Téléchargez `Bouture-Setup.exe`](https://github.com/RRazi44/Bouture/releases/latest/download/Bouture-Setup.exe) et lancez-le.
2. Si Windows affiche un avertissement, choisissez **Informations complémentaires**, puis **Exécuter quand même** :
   l'installateur n'est pas signé.
3. Ouvrez Bouture depuis le bureau, puis **Essayer avec un exemple** pour faire le tour sans toucher à vos fichiers.

Pour désinstaller : Paramètres de Windows, Applications, Bouture.

## Formats et limites

| Famille | Extensions |
|---|---|
| Documents | DOCX, DOCM, ODT, RTF, PDF |
| Présentations et tableurs | PPTX, XLSX, CSV |
| Texte | TXT, MD, TEX |

- La mise en page n'est pas comparée.
- La filiation est déduite du texte et des dates : elle est probable, pas certaine.
- Les PDF numérisés et les anciens `.doc`, `.xls` et `.ppt` ne sont pas lus. Ils sont signalés et jamais proposés au tri.

## Développer

Bouture est écrit en Rust avec [egui](https://github.com/emilk/egui).

```bash
cargo run
```

```bash
cargo test
```

L'installateur se construit depuis Linux, avec `mingw-w64`, `nsis` et la cible Rust `x86_64-pc-windows-gnu` :

```bash
./installer/construire.sh
```

| Dossier | Contenu |
|---|---|
| `src/engine` | lecture des fichiers, familles, filiation, tri |
| `src/ui` | écrans et dessin de la plante |
| `installer` | script de l'installateur Windows |
| `store` | paquet et fiche du Microsoft Store |
| `site` | site de présentation, mis en ligne à chaque modification |
| `docs` | [cadrage](docs/01-cadrage.md), [spécifications](docs/02-specifications.md), [conception](docs/03-conception.md), [plan](docs/04-plan-et-risques.md), [recette](docs/05-recette.md) |

Pour publier une version, changez son numéro dans `Cargo.toml` et complétez le [journal](CHANGELOG.md) :
GitHub construit l'installateur et le met en ligne.

## Licence

Code sous [licence MIT](LICENSE). Polices Bricolage Grotesque et Atkinson Hyperlegible Next sous
[licence SIL OFL](assets/fonts/LICENCES.txt).
