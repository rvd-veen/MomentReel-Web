<p align="center"><img src="web/icon.svg" width="96" alt="MomentReel"></p>

# MomentReel Web

**[Nederlands](#nederlands)** · **[English](#english)**

## Nederlands

MomentReel in de browser: zet video's, foto's en muziek samen op je eigen server en download het resultaat. Proefversie 0.1.0.

### Zo werkt het

De pagina werkt op een telefoon en op een computer.

1. **Video's en foto's**: tik op *+ Toevoegen*. De bestanden worden naar je server geüpload. Pas de volgorde aan met ↑ ↓ of sorteer ze.
2. **Instellingen**: kies waarvoor de video is, de kwaliteit, een titel, muziek en meer. Opties die geen effect hebben zijn grijs of verborgen.
3. **Maken**: tik op *Maak video*. Je mag de pagina sluiten; de server werkt door.
4. **Downloaden**: speel het resultaat af in de browser of download het.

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

Draaien, inkorten, proefje en duur per foto uit de Windows-app.

De conversiecode is een kopie van die van MomentReel, dus een verbetering daar moet ook hier worden gedaan. De image gebruikt de FFmpeg van Jellyfin (GPL).

## English

MomentReel in the browser: put videos, photos and music together on your own server, and download the result. Trial version 0.1.0.

### How it works

The page is in Dutch and works on a phone and on a computer.

1. **Video's en foto's**: tap *+ Toevoegen*. Files are uploaded to your server. Change the order with ↑ ↓ or sort them.
2. **Instellingen**: choose what the video is for, the quality, a title, music and more. Options that have no effect are greyed out or hidden.
3. **Maken**: tap *Maak video*. You may close the page; the server keeps working.
4. **Downloaden**: play the result in the browser or download it.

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

Turning, trimming, sample and per-photo duration of the Windows app.

The conversion code is a copy of MomentReel's, so a fix there has to be made here too. The image uses the FFmpeg of Jellyfin (GPL).
