<p align="center"><img src="assets/logo.png" width="128" alt=""></p>
<h1 align="center">Bouture</h1>

Application Windows écrite en Rust. Elle fonctionne hors ligne et ne demande pas de droits d'administrateur.

**Installer** : [téléchargez `Bouture-Setup.exe`](https://github.com/RRazi44/Bouture/raw/main/telechargement/Bouture-Setup.exe), lancez-le, puis ouvrez Bouture depuis le bureau.

<details>
<summary>Ce que fait l'application (à ouvrir après l'avoir découverte)</summary>

Bouture regroupe les copies d'un même document, dessine leur filiation comme une plante et montre, copie par
copie, les passages qui n'existent nulle part ailleurs. Elle propose ensuite de jeter seulement les copies dont
tout le contenu lu survit dans une autre.

Formats lus : DOCX, DOCM, ODT, PPTX, XLSX, PDF, RTF, TXT, MD, CSV, TEX.
La mise en page n'est pas comparée. La filiation est une reconstitution probable.
</details>

## Développer
```bash
cargo test
```
```bash
./installer/construire.sh
```
La seconde commande produit `dist/Bouture-Setup.exe` depuis Linux (mingw-w64 et NSIS requis).
Les documents de projet sont dans `docs/`, et dévoilent la fonction de l'application.

Code sous licence MIT. Polices sous licence SIL OFL (`assets/fonts/LICENCES.txt`).
