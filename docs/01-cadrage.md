# 1. Cadrage

## Problème
Un document vit en plusieurs exemplaires : `rapport_v2`, `rapport_final`, `rapport_final_corrigé (1)`.
On garde tout, par peur d'effacer la seule copie qui contient un bon paragraphe.

## Proposition
Bouture lit un dossier, regroupe les copies d'un même document, dessine leur filiation comme une
plante et répond à la question : **que perdrait-on en jetant cette copie ?**

## Étude de l'existant (décembre 2026)
| Outil | Ce qu'il fait | Ce qui manque |
|---|---|---|
| dupeGuru, Czkawka, AllDup | doublons exacts ou ressemblants | pas de filiation, pas de réponse passage par passage |
| Duplicate Text Finder | doublons TXT et DOCX | correspondance exacte seulement |
| neardup (Java) | groupes de textes proches | outil de recherche, sans aide au tri |
| Comparaison de Word | deux documents à la fois | ni dossier, ni plus de deux copies |
| Git, historique OneDrive | historique enregistré | ne reconstitue rien après coup |

La généalogie de documents existe en recherche et dans des brevets (par ex. US10133723, sur les
identifiants internes de Word). Bouture n'utilise pas ces identifiants : il compare le texte.
Une recherche de liberté d'exploitation serait nécessaire avant toute vente.

**Fonction différenciante** : pour chaque copie, la liste des passages présents dans aucune autre,
et un tri groupé qui ne retient que les copies dont tout le contenu lu survit ailleurs.
Aucun des outils examinés ne la propose ; l'étude n'est pas exhaustive.

## Critères de réussite
- Une famille de copies est reconnue sans tenir compte des noms de fichiers.
- Aucun tri « sans perte » ne supprime un passage unique (test automatique).
- Un premier résultat en moins de deux clics après le lancement.
- Rien ne quitte l'ordinateur : aucune connexion réseau.

## Hors périmètre
Mise en forme, modifications suivies supprimées, texte dans les images, anciens formats `.doc/.xls/.ppt`,
fusion automatique.
