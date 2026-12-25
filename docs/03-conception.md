# 3. Conception

## Architecture
```
src/engine/  extract  fichier -> passages (phrases, lignes de tableau, empreintes d'images)
             scan     dossier -> documents (rayon, progression, annulation)
             family   documents -> familles, filiation, passages uniques, tri
             sample   dossier d'exemple
src/ui/      app      états et écrans      plant  dessin      theme  couleurs, polices      bin  corbeille
```
Le moteur ne dépend pas de l'interface.

## Algorithmes
- **Passage** : phrase, ou ligne entière de tableau. Un fragment court contenant un nombre garde son
  contexte : « 15 » ailleurs ne suffit pas à le couvrir.
- **Famille** : triplets de mots communs (index inversé), puis composantes connexes.
- **Filiation** : chaque copie se rattache à la copie antérieure la plus ressemblante. C'est une
  reconstitution probable, pas un historique enregistré.
- **Tri sans perte** : on retire de la plus ancienne à la plus récente une copie si l'union des copies
  restantes contient tous ses passages. La plus récente est toujours gardée.
- **Avant la corbeille** : dates et tailles de toute la famille sont relues ; au moindre écart, refus.

## Identité
Nom : une bouture est une plante née d'une autre, comme une copie de document.
Direction : la serre, claire et douce.

| Nom | Hex | Rôle |
|---|---|---|
| Verrière | `#E4EEF3` | fond |
| Givre | `#F9FCFD` | panneaux |
| Nuit | `#1E3B4C` | texte |
| Feuillage | `#3F8F6F` | tiges, action principale |
| Pétale | `#E27A9F` | texte introuvable ailleurs, et rien d'autre |
| Pollen | `#F1BE4B` | copie la plus récente |

Bricolage Grotesque pour les titres, Atkinson Hyperlegible Next pour le reste. Audace concentrée sur la
plante ; tout le reste est discret.
