<p align="center"><img src="web/icon.svg" width="96" alt="MomentReel"></p>

# MomentReel Web

**[Nederlands](#nederlands)** · **[English](#english)**

## Nederlands

MomentReel in de browser: zet video's, foto's en muziek samen op je eigen server en download het resultaat. Proefversie 0.1.0.

### Muziek

Er zitten 10 muziekjes bij, door de app zelf gemaakt en vrij te gebruiken in je video's. Eigen muziek kan ook. Overgangen zijn vloeiend, zoals een regisseur ze maakt (of via zwart, of uit). Met **Maak het levendig** bewegen foto's langzaam. Achter de titel kan een eigen foto, en je kiest een stijl voor de hele video (Origineel, Levendig, Warm, Koel, Zwart-wit of Nostalgie). Alle video's klinken ongeveer even hard en de muziek gaat zachter bij stemmen of andere geluiden (uit te zetten). De muziek begint en eindigt zacht en herhaalt als hij korter is dan de video (alles aan te passen). Een balk toont welk bestand op welk stuk van de muziek valt.

### Slimme volgorde

Je hoeft niets te sorteren. MomentReel kijkt eerst naar de opnamedatum van de camera, dan naar datum en tijd in de bestandsnaam, dan naar het cameranummer (`DSC_0041` hoort vlak voor `DSC_0042`) en als laatste naar de datum van het bestand. Een **?** betekent dat de plek geschat is, een **!** dat jij het bestand buiten de datumvolgorde hebt gezet. **Zet op datum** zet alles terug.

### Zo werkt het

De pagina werkt op een telefoon en op een computer, in het Nederlands of Engels. Kies rechtsboven **NL** of **EN**. De eerste keer volgt de pagina de taal van je browser; je keuze wordt op dat apparaat onthouden.

1. **Video's en foto's**: tik op *+ Toevoegen*. De bestanden worden naar je server geüpload. Pas de volgorde aan met ↑ ↓ of sorteer ze.
2. **Waarvoor?**: tik op *Memory ball*, *Tv*, *Mobiel*, *Anders* of *Socials*. Bij *Socials* kies je het platform (YouTube en Shorts, TikTok, Instagram, Facebook, LinkedIn, X of WhatsApp-status). De passende instellingen worden vooraf ingevuld; pas aan wat je wilt.
3. **Maken**: bekijk eventueel een *Korte demo*. Tik dan op *Maak video…*, controleer het overzicht en geef akkoord. Je mag de pagina sluiten; de server werkt door.
4. **Downloaden**: speel het resultaat af in de browser of download het.

Met *Nieuwe video* begin je opnieuw: de lijst, titel, muziek en instellingen worden gewist. Gemaakte video's en je originelen blijven staan.

<table>
<tr><td width="50%" valign="top"><img src="docs/1-bestanden.png" width="100%" alt="1. Bestanden toevoegen"><br><sub>1. Bestanden toevoegen</sub></td><td width="50%" valign="top"><img src="docs/2-instellingen.png" width="100%" alt="2. Instellingen"><br><sub>2. Instellingen</sub></td></tr>
<tr><td width="50%" valign="top"><img src="docs/3-maken.png" width="100%" alt="3. Video maken"><br><sub>3. Video maken</sub></td><td width="50%" valign="top"><img src="docs/4-downloaden.png" width="100%" alt="4. Downloaden"><br><sub>4. Downloaden</sub></td></tr>
</table>

<p align="center"><img src="docs/donker.png" width="300" alt="Donkere weergave"><br><sub>Op een toestel in donkere modus is de pagina donker.</sub></p>

De stijl: ronde kaarten, een glazen balk bovenin en onderin, en grote knoppen die op een telefoon goed te raken zijn.

### Een bestand aanpassen

Met ✎ naast een bestand kun je draaien, spiegelen en het begin en eind kiezen. Onder **Meer aanpassen** staan kantelen (rechtzetten), helderheid, snelheid en geluid. Je eigen bestand blijft zoals het was. Het voorbeeld werkt voor bestanden die je browser kan afspelen.

### Wat je kunt instellen

| Instelling | Wat het doet |
|---|---|
| Waarvoor? | Memory ball, Tv, Mobiel, Anders of Socials, elk met eigen beginwaarden. Socials kent ook staand 4:5 en 1440 × 2560. Formaten: memory ball 480×480, vierkant 720 of 1080, tv 720p, 1080p, 2K (2560×1440) of 4K (3840×2160), telefoon staand. De pagina zegt welk formaat bij je bestanden past |
| Belasting server | Hoeveel de server mag werken: vol, half of rustig (helft of kwart van de processorkernen) |
| Kwaliteit | Normaal, Hoog of Beste; hoger geeft een groter bestand |
| Samenvoegen tot één video | Aan: alles achter elkaar. Uit: een aparte video per bestand |
| Beeld | *Alles zien* (balken) of *Vullen* (randen wegsnijden) |
| Overgang | *Vloeiend* (standaard; na meer dan zes uur eerst even naar zwart), *Via zwart* of *Geen* |
| Seconden per foto | Hoe lang elke foto in beeld blijft |
| Titel | Een titel van 3 seconden aan het begin, desgewenst over het eerste beeld |
| Muziek | Eigen muziek eronder, met apart volume voor muziek en video's |
| Videokaart | Sneller maken; lukt het niet, dan doet de processor het |

### Zo gaat je bestand door de app

```mermaid
flowchart LR
    A[Telefoon of pc] -->|uploaden| B[Jouw server]
    B --> C{Videokaart lukt?}
    C -->|ja| D[Maken met videokaart]
    C -->|nee| E[Maken met processor]
    D --> F[Afspelen of downloaden]
    E --> F
```

### Bestanden van je NAS of server kiezen

Naast uploaden kun je video's, foto's en muziek kiezen uit een map op de server. Er wordt niets gekopieerd en je originelen blijven ongewijzigd.

Voeg in de stack onder `volumes` je map toe, met `:ro` (alleen lezen) erachter:

```yaml
      - /pad/naar/videos:/media/videos:ro
      - /pad/naar/muziek:/media/muziek:ro
```

Elke map onder `/media` verschijnt in de kiezer. Ook grote mappen blijven handig: toon alles, alleen video's of alleen foto's, zoek op naam (ook in submappen), sorteer op naam of datum, bekijk voorbeeldplaatjes en kies alles wat gevonden is in één keer. Je keuze blijft staan als je naar een andere map gaat. Zonder gekoppelde map zijn de knoppen *Kiezen van de server* en *Muziek van de server* niet zichtbaar. Iedereen die de pagina kan openen, kan uit deze mappen kiezen: stel dus een wachtwoord in als dat niet mag.

<p align="center"><img src="docs/server.png" width="300" alt="Kiezen van de server"></p>

### Starten

Plak deze stack in Portainer (*Stacks → Add stack*), of bewaar hem als `docker-compose.yml` en draai `docker compose up -d`. Open daarna `http://jouw-server:8080`. Je hoeft zelf niets te bouwen: GitHub Actions maakt de image.

```yaml
services:
  momentreel:
    # Built by GitHub Actions; use "build: ." instead to build it yourself.
    image: ghcr.io/rvd-veen/momentreel-web:latest
    pull_policy: always
    container_name: momentreel
    init: true
    restart: unless-stopped
    ports:
      - "8080:8080"
    volumes:
      - ./data:/data
      # Optional: folders to pick videos, photos and music from, read only.
      # - /path/to/your/media:/media:ro
    # Intel graphics card; remove these two lines when there is none.
    devices:
      - /dev/dri:/dev/dri
    environment:
      - TZ=UTC
      # Optional; the user name is momentreel.
      # - MOMENTREEL_PASSWORD=
```

- `8080:8080`: is poort 8080 al bezet, verander dan alleen het eerste getal.
- `./data:/data`: hier staan je bestanden. Zet links gerust een eigen map.
- `/dev/dri`: heeft je server geen videokaart, haal de twee regels `devices` dan weg.
- Wil je een wachtwoord, haal dan het `#` weg bij `MOMENTREEL_PASSWORD` en vul er een in.

- Geüploade bestanden en gemaakte video's blijven in de datamap tot je ze verwijdert.
- Geef je `/dev/dri` door aan de container, dan wordt eerst de videokaart (Intel Quick Sync) geprobeerd; lukt dat niet, dan doet de processor het werk. Het containerlog meldt welke van de twee.
- Bedoeld voor je thuisnetwerk. Zet het niet op internet zonder inlog en HTTPS.

### Niet in deze versie

Dit kan wel in de Windows-app, maar hier niet: draaien en inkorten, afspelen van losse delen vóór het maken, duur per foto, pauzeren of stoppen en bewaren, de schatting van lengte en grootte, en de indeling die met een breed scherm meeschaalt.

De conversiecode is een kopie van die van MomentReel, dus een verbetering daar moet ook hier worden gedaan. De image gebruikt de FFmpeg van Jellyfin (GPL).

## English

MomentReel in the browser: put videos, photos and music together on your own server, and download the result. Trial version 0.1.0.

### Music

Ten pieces come with the app, synthesised by the app itself and free to use in your videos. Your own music works too. Transitions are smooth, the way a director makes them (or through black, or off). **Make it lively** moves photos slowly. The title can have a photo of your own behind it, and you pick a style for the whole video (Original, Vivid, Warm, Cool, Mono or Nostalgia). All videos sound about equally loud and the music goes down when voices or other sounds are heard (can be turned off). Music fades in and out and repeats when it is shorter than the video (all adjustable). A bar shows which file falls on which part of the music.

### Smart order

Nothing to sort by hand. MomentReel looks at the camera's recording date first, then date and time in the file name, then the camera number (`DSC_0041` goes right before `DSC_0042`) and last the date of the file. A **?** means the place is an estimate, a **!** that you moved the file out of date order. **Put in date order** puts everything back.

### How it works

The page works on a phone and on a computer, in English or Dutch. Choose **EN** or **NL** at the top right. The first time it follows the language of your browser; your choice is remembered on that device.

1. **Videos and photos**: tap *+ Add*. Files are uploaded to your server. Change the order with ↑ ↓ or sort them.
2. **What is it for?**: tap *Memory ball*, *TV*, *Mobile*, *Other* or *Socials*. With *Socials* you pick the platform (YouTube and Shorts, TikTok, Instagram, Facebook, LinkedIn, X or WhatsApp status). Suitable settings are filled in; change what you like.
3. **Make**: watch a *Short demo* if you want. Then tap *Make video…*, check the summary and confirm. You may close the page; the server keeps working.
4. **Download**: play the result in the browser or download it.

*New video* starts over: the list, title, music and settings are cleared. Made videos and your originals stay.

<table>
<tr><td width="50%" valign="top"><img src="docs/en-1-bestanden.png" width="100%" alt="1. Add files"><br><sub>1. Add files</sub></td><td width="50%" valign="top"><img src="docs/en-2-instellingen.png" width="100%" alt="2. Settings"><br><sub>2. Settings</sub></td></tr>
<tr><td width="50%" valign="top"><img src="docs/en-3-maken.png" width="100%" alt="3. Make the video"><br><sub>3. Make the video</sub></td><td width="50%" valign="top"><img src="docs/en-4-downloaden.png" width="100%" alt="4. Download"><br><sub>4. Download</sub></td></tr>
</table>

<p align="center"><img src="docs/en-donker.png" width="300" alt="Dark mode"><br><sub>On a device in dark mode the page is dark.</sub></p>

The look: rounded cards, a glass bar at the top and bottom, and large buttons that are easy to hit on a phone.

### Changing a file

Use ✎ next to a file to turn or mirror it and choose start and end. **More changes** has tilt (straighten), brightness, speed and sound. Your own file stays as it was. The preview works for files your browser can play.

### Settings

| Setting | What it does |
|---|---|
| What is it for? | Memory ball, TV, mobile, other or socials, each with its own starting values. Socials also offers portrait 4:5 and 1440 × 2560. Sizes: memory ball 480×480, square 720 or 1080, TV 720p, 1080p, 2K (2560×1440) or 4K (3840×2160), portrait phone. The page says which size suits your files |
| Server load | How much the server may work: full, half or calm (half or a quarter of the processor cores) |
| Quality | Normal, high or best; higher makes a larger file |
| Join into one video | On: one video. Off: a separate video per file |
| Picture | *Show all* (bars) or *Fill* (crop the edges) |
| Transition | *Smooth* (default; more than six hours apart it goes to black first), *Through black* or *None* |
| Seconds per photo | How long each photo is shown |
| Title | A 3 second title at the start, optionally over the first picture |
| Music | Your own music, with separate volumes for music and videos |
| Graphics card | Faster; when it fails the processor does the work |

### What happens to your file

```mermaid
flowchart LR
    A[Phone or PC] -->|upload| B[Your server]
    B --> C{Graphics card works?}
    C -->|yes| D[Made with graphics card]
    C -->|no| E[Made with processor]
    D --> F[Play or download]
    E --> F
```

### Picking files from your NAS or server

Besides uploading you can pick videos, photos and music from a folder on the server. Nothing is copied and your originals stay unchanged.

Add your folder under `volumes` in the stack, followed by `:ro` (read only):

```yaml
      - /path/to/videos:/media/videos:ro
      - /path/to/music:/media/music:ro
```

Every folder under `/media` shows up in the picker. Large folders stay easy: show everything, only videos or only photos, search by name (also in subfolders), sort by name or date, see previews and select everything that was found at once. Your selection stays when you move to another folder. Without a mounted folder the buttons *Choose from the server* and *Music from the server* are hidden. Anyone who can open the page can pick from these folders, so set a password if that is not wanted.

<p align="center"><img src="docs/en-server.png" width="300" alt="Choose from the server"></p>

### Start

Paste this stack into Portainer (*Stacks → Add stack*), or save it as `docker-compose.yml` and run `docker compose up -d`. Then open `http://your-server:8080`. There is nothing to build yourself: GitHub Actions makes the image.

```yaml
services:
  momentreel:
    # Built by GitHub Actions; use "build: ." instead to build it yourself.
    image: ghcr.io/rvd-veen/momentreel-web:latest
    pull_policy: always
    container_name: momentreel
    init: true
    restart: unless-stopped
    ports:
      - "8080:8080"
    volumes:
      - ./data:/data
      # Optional: folders to pick videos, photos and music from, read only.
      # - /path/to/your/media:/media:ro
    # Intel graphics card; remove these two lines when there is none.
    devices:
      - /dev/dri:/dev/dri
    environment:
      - TZ=UTC
      # Optional; the user name is momentreel.
      # - MOMENTREEL_PASSWORD=
```

- `8080:8080`: if port 8080 is taken, change only the first number.
- `./data:/data`: your files live here. Use any folder on the left side.
- `/dev/dri`: if your server has no graphics card, remove the two `devices` lines.
- For a password, remove the `#` before `MOMENTREEL_PASSWORD` and fill one in.

- Files you upload and videos that are made stay in the data folder until you remove them.
- With `/dev/dri` passed to the container the graphics card (Intel Quick Sync) is tried; when that fails the processor does the work. The container log says which.
- Meant for your home network. Do not put it on the internet without a login and HTTPS.

### Not in this version

The Windows app has these, this version does not: turning and trimming, playback of single parts before making, duration per photo, pause or stop and keep, the estimate of length and size, and the layout that adapts to a wide screen.

The conversion code is a copy of MomentReel's, so a fix there has to be made here too. The image uses the FFmpeg of Jellyfin (GPL).
