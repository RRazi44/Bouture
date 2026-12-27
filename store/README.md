# Publier Bouture sur le Microsoft Store

## 1. Le compte et le nom
1. Créer un compte développeur **individuel** (gratuit) sur [Partner Center](https://partner.microsoft.com/dashboard).
2. Apps and games, **New product**, **MSIX or PWA app**, puis réserver le nom « Bouture ».
3. Ouvrir **Product identity** et recopier les trois valeurs dans `identite.json` :

| Partner Center | `identite.json` |
|---|---|
| Package/Identity/Name | `nom` |
| Package/Identity/Publisher | `editeur` |
| Package/Properties/PublisherDisplayName | `editeurAffiche` |

Ces valeurs sont publiques : elles figurent dans chaque paquet installé.

## 2. Le paquet
À chaque modification, l'action « essai windows » construit le paquet, l'installe sur un vrai Windows et vérifie le tri.
Le paquet est joint à l'action sous le nom `paquet-store`. Il n'est pas signé : le Store s'en charge.

## 3. Les champs à remplir

**Catégorie** : Utilitaires et outils. **Prix** : gratuit. **Langue** : français.

**Politique de confidentialité** : https://rrazi44.github.io/Bouture/confidentialite.html

**Site web** : https://rrazi44.github.io/Bouture/

**Assistance** : https://github.com/RRazi44/Bouture/issues

**Description courte**
> Dix copies du même document. Laquelle peut partir ?

**Description**
> `rapport_v2`, `rapport_final`, `rapport_final (1)`… On garde tout, de peur d'effacer la seule copie qui contient un bon paragraphe.
>
> Choisissez un dossier : Bouture retrouve les copies d'un même texte, même renommées, et dessine laquelle vient de laquelle, comme une plante. Pour chaque copie, elle montre le texte qui n'existe dans aucune autre.
>
> Vous pouvez ensuite trier : seules partent à la corbeille les copies dont tout le texte et toutes les images existent dans celles que vous gardez.
>
> Tout se passe sur votre ordinateur. Bouture n'a pas de compte, pas de publicité, et n'envoie aucun fichier.
>
> Formats lus : DOCX, DOCM, ODT, RTF, PDF, PPTX, XLSX, CSV, TXT, MD et TEX. La mise en page n'est pas comparée. Les PDF numérisés ne sont pas lus.

**Fonctionnalités**
- Retrouve les copies d'un document par leur contenu
- Dessine la filiation des versions
- Surligne le texte unique à chaque copie
- Trie sans perdre de texte, avec la corbeille de Windows
- Rassemble les passages absents de la dernière version

**Mots clés** : doublons, documents, versions, copies, tri, fichiers, Word

**Captures** : les trois images de `captures/`, dans l'ordre.

**Classification d'âge** : répondre non à tout (ni violence, ni achats, ni échanges entre utilisateurs, ni partage de position).

**Justification de `runFullTrust`** (à coller en anglais)
> Bouture is a classic Win32 desktop application written in Rust and packaged as MSIX. It needs full trust to read the documents in the folder the user picks and to move the copies the user confirms to the Recycle Bin. It makes no network connection.

**Notes pour la certification** (à coller en anglais)
> No account is needed. On the first screen, click "Essayer avec un exemple" to create a sample folder. Click "Trier 4 copies", then "Mettre à la corbeille" to move four sample files to the Recycle Bin. The interface is in French.

## 4. Après la publication
Remplacer le bouton de téléchargement du site et du README par le lien du Store.
