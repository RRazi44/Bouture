// La démonstration reprend l'exemple fourni avec l'application.
"use strict";
(() => {
  const COPIES = [
    { nom: "jardin.txt", date: "22 octobre", parent: null, voie: 0, cote: 1, ailleurs: "jardin_v3.txt" },
    { nom: "jardin_v2.txt", date: "4 novembre", parent: 0, voie: 0, cote: -1, ailleurs: "jardin_v3.txt" },
    { nom: "jardin_v2 - Copie.txt", date: "5 novembre", parent: 1, voie: 1, cote: 1, ailleurs: "jardin_v2.txt" },
    { nom: "jardin_v2_ruches.txt", date: "12 novembre", parent: 1, voie: -1, cote: -1,
      unique: ["Une apicultrice du quartier propose d'installer deux ruches au fond du terrain."] },
    { nom: "jardin_v3.txt", date: "18 novembre", parent: 1, voie: 0, cote: 1, ailleurs: "jardin_v3_outils.txt" },
    { nom: "jardin_v3_outils.txt", date: "1er décembre", parent: 4, voie: 1, cote: 1,
      unique: ["La quincaillerie Morel prête les outils pendant toute la première année."] },
    { nom: "jardin_FINAL.txt", date: "16 décembre", parent: 4, voie: 0, cote: 1, derniere: true,
      unique: ["Merci à la mairie pour son soutien depuis le début du projet."] },
  ];
  const GARDEES = [3, 5, 6];
  const NS = "http://www.w3.org/2000/svg";
  const calme = matchMedia("(prefers-reduced-motion: reduce)");
  const plante = document.getElementById("plante");
  const fiche = document.getElementById("fiche");
  const lecture = document.getElementById("lecture");
  const trier = document.getElementById("trier");
  let triee = false, choisie = 3, largeur = 0;

  const svg = (tag, attrs, parent) => {
    const e = document.createElementNS(NS, tag);
    for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, v);
    parent?.append(e);
    return e;
  };
  const html = (tag, texte, parent) => {
    const e = document.createElement(tag);
    e.textContent = texte;
    parent?.append(e);
    return e;
  };

  const lame = (g, x, y, dx, dy, couleur) => {
    const [px, py] = [-dy * 0.52, dx * 0.52];
    svg("path", { d: `M${x} ${y}Q${x + dx / 2 + px} ${y + dy / 2 + py} ${x + dx} ${y + dy}Q${x + dx / 2 - px} ${y + dy / 2 - py} ${x} ${y}Z`, fill: couleur }, g);
  };
  const feuilles = (g, x, y, s) => {
    lame(g, x, y + 5 * s, -25 * s, -13 * s, "var(--feuillage)");
    lame(g, x, y + 5 * s, 25 * s, -13 * s, "var(--feuillage)");
  };
  const bouton = (g, x, y, s) => {
    lame(g, x, y + 10 * s, 0, -30 * s, "var(--petale)");
    lame(g, x, y + 13 * s, -9 * s, -20 * s, "var(--feuillage)");
    lame(g, x, y + 13 * s, 9 * s, -20 * s, "var(--feuillage)");
  };
  const fleur = (g, x, y, s) => {
    for (let k = 0; k < 5; k++)
      svg("ellipse", { cx: x, cy: y - 12.5 * s, rx: 7 * s, ry: 9.5 * s, fill: "var(--petale)", transform: `rotate(${72 * k} ${x} ${y})` }, g);
    svg("circle", { cx: x, cy: y, r: 6 * s, fill: "var(--pollen)" }, g);
  };
  const pot = (g, x, y, s) => {
    svg("path", { d: `M${x - 46 * s} ${y + 10 * s}H${x + 46 * s}L${x + 31 * s} ${y + 68 * s}H${x - 31 * s}Z`, fill: "var(--terre)" }, g);
    svg("rect", { x: x - 53 * s, y, width: 106 * s, height: 17 * s, rx: 5 * s, fill: "var(--terre-sombre)" }, g);
  };

  function dessiner() {
    largeur = plante.clientWidth;
    const etroit = largeur < 520;
    const liste = triee ? GARDEES : COPIES.map((_, i) => i);
    const pas = 62, haut = COPIES.length * pas + 118;
    plante.style.height = `${haut}px`;
    plante.replaceChildren();
    const dessin = svg("svg", { width: largeur, height: haut, "aria-hidden": "true" }, plante);
    const tiges = svg("g", {}, dessin), organes = svg("g", {}, dessin);
    // Sur petit écran, la tige passe à gauche et tous les noms à droite.
    const tronc = etroit ? 56 : largeur * 0.46;
    const ecart = etroit ? 46 : 58;
    const sol = haut - 76;
    const place = {};
    liste.forEach((i, rang) => {
      const c = COPIES[i];
      const voie = triee ? 0 : etroit ? Math.abs(c.voie) : c.voie;
      place[i] = { voie, x: tronc + voie * ecart + Math.sin(rang * 1.7) * 4, y: sol - 34 - rang * pas, rang };
    });
    const tige = (d, rameau, rang) => {
      const t = svg("path", { d, pathLength: 1, class: rameau ? "tige rameau" : "tige" }, tiges);
      t.style.animationDelay = `${rang * 0.11}s`;
    };
    const base = place[liste[0]];
    tige(`M${tronc} ${sol + 6}L${base.x} ${base.y}`, false, 0);
    liste.forEach((i, rang) => {
      const p = place[i];
      const origine = triee ? (rang ? liste[rang - 1] : null) : COPIES[i].parent;
      if (origine === null) return;
      const o = place[origine], y = o.y - pas;
      const droit = y - p.y > 1 ? `L${p.x} ${p.y}` : "";
      tige(`M${o.x} ${o.y}C${o.x} ${o.y - pas * 0.55} ${p.x} ${y + pas * 0.5} ${p.x} ${y}${droit}`, p.voie !== 0, rang);
    });
    pot(dessin, tronc, sol, 1);

    liste.forEach((i, rang) => {
      const c = COPIES[i], p = place[i];
      if (c.derniere) svg("circle", { cx: p.x, cy: p.y, r: 28, fill: "var(--pollen-clair)" }, organes);
      if (i === choisie) svg("circle", { cx: p.x, cy: p.y, r: 28, fill: "none", stroke: "var(--nuit)", "stroke-width": 2, class: "choix" }, organes);
      const g = svg("g", { class: "organe", "data-copie": i }, organes);
      g.style.animationDelay = `${0.25 + rang * 0.11}s`;
      g.style.setProperty("--chute", `${sol - p.y + 60}px`);
      (c.unique ? fleur : feuilles)(g, p.x, p.y, 1);

      const b = document.createElement("button");
      b.type = "button";
      b.append(c.nom);
      html("span", c.derniere ? `${c.date}, la plus récente` : `${c.date}, ${c.unique ? "texte unique" : "rien à perdre"}`, b);
      const cote = etroit ? 1 : triee ? (rang % 2 ? -1 : 1) : c.cote;
      b.className = `copie${c.unique ? " unique" : ""}${cote < 0 ? " gauche" : ""}`;
      b.setAttribute("aria-pressed", i === choisie);
      b.dataset.copie = i;
      // Un nom posé à côté d'un rameau passe de l'autre côté de celui-ci.
      const recul = etroit && !triee ? ecart : !etroit && !triee && i === 1 ? ecart : Math.abs(p.voie) * ecart;
      const x = tronc + cote * (recul + 32);
      b.style.top = `${p.y - 25}px`;
      if (cote > 0) b.style.left = `${x}px`;
      else b.style.right = `${largeur - x}px`;
      b.addEventListener("click", () => choisir(i));
      plante.append(b);
    });
  }

  function choisir(i) {
    choisie = i;
    plante.querySelectorAll(".copie").forEach((b) => b.setAttribute("aria-pressed", b.dataset.copie === String(i)));
    const g = plante.querySelector(`.organe[data-copie="${i}"]`);
    plante.querySelector(".choix")?.remove();
    const boite = g.getBBox();
    svg("circle", { cx: boite.x + boite.width / 2, cy: boite.y + boite.height / 2, r: 28, fill: "none", stroke: "var(--nuit)", "stroke-width": 2, class: "choix" }, g.parentNode);
    lire();
  }

  function lire() {
    const c = COPIES[choisie];
    lecture.replaceChildren();
    html("h2", c.unique ? `Seule ${c.nom} contient :` : `${c.nom} peut partir`, lecture);
    const p = html("p", "", lecture);
    if (c.unique) html("mark", c.unique[0], p);
    else p.textContent = `Tout son texte se retrouve aussi dans ${c.ailleurs}.`;
  }

  trier.addEventListener("click", () => {
    if (triee) {
      triee = false;
      choisie = 3;
      trier.textContent = "Trier 4 copies";
      dessiner();
      lire();
      return;
    }
    trier.disabled = true;
    plante.querySelector(".choix")?.remove();
    plante.querySelectorAll(".organe").forEach((g) => {
      if (GARDEES.includes(Number(g.dataset.copie))) return;
      g.style.animationDelay = "0s";
      g.classList.add("tombe");
      plante.querySelector(`.copie[data-copie="${g.dataset.copie}"]`).disabled = true;
    });
    setTimeout(() => {
      triee = true;
      choisie = -1;
      dessiner();
      lecture.replaceChildren();
      html("h2", "4 copies à la corbeille", lecture);
      html("p", "Aucun passage perdu. Les trois copies gardées contiennent chacune du texte unique.", lecture);
      trier.textContent = "Recommencer";
      trier.disabled = false;
    }, calme.matches ? 0 : 950);
  });

  function etagere() {
    const s = document.getElementById("etagere");
    for (const [x, h, fleurie] of [[100, 190, false], [262, 350, true], [420, 130, false]]) {
      const y = 372;
      svg("path", { d: `M${x} ${y}V${y - h + 60}`, stroke: "var(--feuillage)", "stroke-width": 7, "stroke-linecap": "round" }, s);
      for (let k = 0; k < Math.floor(h / 100); k++) feuilles(s, x, y - 28 - k * 72, 1.8);
      if (fleurie) fleur(s, x, y - h + 60, 2.5);
      else bouton(s, x, y - h + 60, 1.7);
      pot(s, x, y, 1);
    }
  }

  fiche.hidden = false;
  dessiner();
  lire();
  etagere();
  addEventListener("resize", () => { if (plante.clientWidth !== largeur) dessiner(); });
})();
