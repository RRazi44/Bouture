# 4. Plan et risques

| Jalon | Contenu | Livrable |
|---|---|---|
| J1 Cadrage | besoin, existant | docs 01 et 02 |
| J2 Conception | architecture, identité | doc 03, logo |
| J3 Moteur | F1, F3, F5, F6 | `src/engine`, tests |
| J4 Interface | F1 à F8 | `src/ui` |
| J5 Recette | tests, essai Windows | doc 05 |
| J6 Livraison | installateur, dépôt | `Bouture-Setup.exe`, version 1.0.0 |

| Risque | Gravité | Réponse |
|---|---|---|
| Perte de contenu utile | forte | corbeille, contrôle avant envoi, règle prudente en cas de doute |
| PDF mal formé | moyenne | lecture isolée, fichier signalé comme non lu |
| Très grands dossiers | moyenne | calcul parallèle, limites de taille, annulation |
| Alerte SmartScreen (pas de signature) | moyenne | expliquée à la livraison |

Méthodes suivies : `frontend-design` (local), `leonardomso/rust-skills` et `automazeio/ccpm` (GitHub, lus comme guides).
