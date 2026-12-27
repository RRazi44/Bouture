# 5. Recette

| Vérification | Moyen | Résultat |
|---|---|---|
| Moteur (17 tests, dont « le tri ne perd jamais un passage » sur 25 dossiers aléatoires) | `cargo test` | réussi |
| Les mêmes tests sur un vrai Windows | GitHub Actions | réussi |
| Qualité du code | `cargo clippy --all-targets` | aucun avertissement |
| DOCX, ODT, RTF, PDF produits par python-docx, LibreOffice et ReportLab | essai manuel | une seule famille, 22 copies |
| 2 540 documents dont une famille de 40 longues copies | `tests/charge.rs` | 13 s sans optimisation |
| Installation, raccourci bureau, lancement par le raccourci | Wine 9 | réussi |
| Exemple, tri de 4 copies, envoi à la corbeille | Wine 9 | réussi, 4 fichiers retrouvés dans la corbeille |
| Désinstallation | Wine 9 | aucun fichier de l'application restant |
| Installateur et paquet Store : raccourci, exemple, tri de 4 copies vers la corbeille | Windows Server 2025, GitHub Actions | réussi |

## Non vérifié
- Windows 10, et un PC avec carte graphique : l'essai automatique utilise Windows Server 2025 sans carte graphique.
- Les fichiers OneDrive « en ligne seulement » et les lecteurs réseau.
- Un lecteur d'écran.

## Limites connues
- L'installateur n'est pas signé : SmartScreen affiche un avertissement au premier lancement.
- Une image convertie d'un format à l'autre (RTF surtout) est jugée différente. L'erreur va dans le sens prudent.
