# 2. Spécifications

| Id | En tant qu'utilisateur, je veux… | Critère d'acceptation | Priorité |
|---|---|---|---|
| F1 | choisir ou déposer un dossier | analyse en arrière-plan, progression, annulation | Must |
| F2 | essayer sans mes fichiers | exemple fourni en un clic | Must |
| F3 | voir les familles de copies | regroupement par contenu | Must |
| F4 | voir la filiation | plante : temps vers le haut, une branche par divergence | Must |
| F5 | savoir ce qu'une copie est seule à contenir | passages listés, reformulations à part | Must |
| F6 | jeter les copies superflues | corbeille Windows, confirmation, contrôle avant l'envoi | Must |
| F7 | récupérer le texte absent de la plus récente | export d'un fichier texte | Should |
| F8 | ouvrir ou localiser un fichier | application par défaut, Explorateur | Should |

Formats : DOCX, DOCM, ODT, PPTX, XLSX, PDF, RTF, TXT, MD, CSV, TEX.

## Exigences non fonctionnelles
- Windows 10/11 64 bits, installation sans droits d'administrateur.
- Un fichier illisible n'est jamais déclaré superflu ; il est compté et signalé.
- Les fichiers OneDrive « en ligne seulement » ne sont pas téléchargés.
- Texte lisible (contraste AA), navigation possible au clavier, animations désactivables par Windows.
