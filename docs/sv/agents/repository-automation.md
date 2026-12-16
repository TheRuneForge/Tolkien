# Automatisering i repot

Vad repot gör automatiskt och vad det behöver från ägaren. Läs detta innan du ändrar mergeprocessen eller ett beroendeverktyg.

## Pull request-livscykel och mergepolicy

### Grenar och skydd

- dev tas bort efter den här synkroniseringen. När grenen är borttagen riktas utvecklings-PR:ar mot main.
- main blir den skyddade integrations- och releasegrenen när dev har tagits bort; den pågående synkroniseringen från dev till main styrs av ägaren.
- Pusha aldrig direkt till en skyddad gren. Det aktiva main-rulesetet gäller standardgrenen; API:t för tillämpliga regler returnerar inga regler för dev. Klassisk branch protection har inte verifierats. Kontrollera alltid reglerna för målgrenen.
- Rulesets tillåter endast squash, kräver linjär historik och skyddar grenarna mot borttagning och icke-fast-forward-uppdateringar. `main` kräver CodeQL och eventuella projektspecifika byggkontroller. CodeRabbit hanteras som ett separat krav på genomförd granskning, inte som en obligatorisk GitHub-statuskontroll: SKIPPED och Review rate limited kan passera utan att någon granskning har genomförts.
- Main-rulesetet kräver ett godkännande från utsedd granskargrupp för filer som matchar *.yml, *.yaml och *.md. Det finns ingen CODEOWNERS-fil, så inga ytterligare sökvägsbaserade ägarkrav tillämpas för workflow- eller skriptfiler.
- Alla fem repos tillåter auto-merge och squash, inaktiverar merge- och rebase-commits och tar automatiskt bort mergade head-grenar. Auto-merge måste ändå aktiveras separat för varje PR.
- Ingen merge-kö används. Lägg inte till en kö eller `merge_group`-triggers utan uttrycklig begäran från ägaren.

### Standardflöde

1. Öppna en Draft-PR och låt den vara Draft medan arbetet pågår.
2. Slutför lokala tester, lintning, kodgranskning och säkerhetsgranskning. Samla fixar och pushar; använd inte CI för iterativ felsökning.
3. När ändringen är färdig, markera PR:en Ready for review. Det kan starta automatisk CodeRabbit-granskning endast där repot är berättigat; publika repos med färre än 10 stjärnor får ingen automatisk granskning. Aktivera inte auto-merge ännu.
4. Verifiera att CodeRabbit har granskat aktuell PR-commit. SKIPPED, Review rate limited eller en grön status utan en faktisk granskning räcker inte. I dessa publika repos med färre än 10 stjärnor startas granskningen manuellt, antingen genom kryssrutan Trigger review i CodeRabbits statuskommentar eller genom kommentaren @coderabbitai review. Kommentaren granskar commits som pushats sedan föregående granskning. Om CodeRabbit säger att senaste committen redan granskats och en fullständig ny granskning behövs, använd @coderabbitai full review. Kontrollera att granskningskvittots commit-SHA motsvarar aktuell PR-head. Vid kvotbegränsning: kontrollera med @coderabbitai rate limit, vänta tills kapacitet fyllts på och använd sedan en av metoderna en gång. Undvik upprepade begäranden och onödiga pushar. Varje ny commit efter granskning kräver en ny granskning före merge.
5. Bedöm granskningsfynden och åtgärda eller motivera dem. Hämta SHA-värdet från den senaste CodeRabbit-granskningen och kontrollera att det motsvarar aktuell PR-head. Kontrollera att ägaren uttryckligen har godkänt just denna PR, att alla obligatoriska mänskliga godkännanden finns och att samtliga obligatoriska statuskontroller är gröna. Aktivera först därefter auto-merge med squash och --match-head-commit "$REVIEWED_HEAD_SHA".
6. När den granskade headen, ägarens godkännande, samtliga obligatoriska mänskliga godkännanden och statuskontroller är uppfyllda kan GitHub squash-merga PR:en omedelbart. Frys head fram till merge. Kringgå, försvaga eller ta aldrig bort skydd i tysthet. Om en ny commit tillkommer före merge ska auto-merge stängas av och granskningsflödet göras om.
7. Om ett nytt fynd kommer eller någon pushar en ny commit före merge: stäng av auto-merge omedelbart, återför PR:en till Draft, åtgärda alla fynd i en sammanhängande ändring, validera lokalt, markera den Ready igen och invänta en ny CodeRabbit-granskning av den nya committen innan auto-merge aktiveras. Pusha inte nytt arbete till en Ready-PR utan att begära en ny granskning.
8. Efter lyckad squash-merge tar GitHub automatiskt bort head-grenen. Om ett fel upptäcks senare, öppna en ny korrigerande PR; skriv inte om delad historik och behandla inte merge till `main` som oåterkallelig.

### Knyt auto-merge till den granskade committen

Hämta commit-SHA från CodeRabbits senaste inskickade granskning och jämför den med aktuell PR-head innan auto-merge aktiveras. Använd samma SHA med GitHub CLI-flaggan --match-head-commit:

~~~sh
set -euo pipefail
PR=123
REVIEWED_HEAD_SHA="$(gh pr view "$PR" --json reviews --jq '[.reviews[] | select(.author.login == "coderabbitai")][-1].commit.oid')"
CURRENT_HEAD_SHA="$(gh pr view "$PR" --json headRefOid --jq '.headRefOid')"
test -n "$REVIEWED_HEAD_SHA"
test "$REVIEWED_HEAD_SHA" = "$CURRENT_HEAD_SHA"
gh pr merge "$PR" --auto --squash --match-head-commit "$REVIEWED_HEAD_SHA"
~~~

Detta hindrar auto-merge från att aktiveras för en annan head än den som granskades. Pusha inte efter att auto-merge aktiverats. Om en ny commit tillkommer, stäng av auto-merge och gör om granskningsflödet.

### CodeRabbit och granskningskvoter

CodeRabbit är ett krav i PR-processen på att granskningen faktiskt ska vara genomförd, inte en obligatorisk GitHub-statuskontroll. SKIPPED eller en godkänd Review rate limited-kontroll kan förekomma utan att någon granskning har genomförts. Räkna aldrig något av detta som bevis på granskning.

Den inkluderade granskningskvoten gäller per utvecklaridentitet och fylls på över ett rullande tidsfönster, inte genom en full återställning varje hel timme. Den faktiska påfyllningstakten anpassas och kan vara lägre än planens angivna maxnivå. Använd granskningskvittot eller @coderabbitai rate limit för att se aktuell kapacitet. Om kvoten är slut, vänta; aktivera inte auto-merge under väntetiden. Bind aktiveringen till granskad commit med --match-head-commit och pusha inte efter att auto-merge aktiverats.

Om granskningar ska stoppas tills inkluderad kapacitet fyllts på, aktivera inte **Pay as you go file reviews**. Om valet **After included review limits** finns, ställ det på **Off**. Välj inte **Automatic** eller **On demand** om ägaren inte uttryckligen har godkänt betalda granskningar över kvoten.

### CodeRabbit Configuration V3

Kopiera inte en V2-YAML-konfiguration och lägg bara till `version: 3`. V3 ändrar konfigurationsstrukturen och de kanoniska fältnamnen; okända eller utfasade nycklar översätts inte automatiskt. V3:s egna pre-merge-kontroller och sökvägsinstruktioner hanteras som Markdown-filer under `.coderabbit/`, medan repot aktiverar konfigurationen via sin primära `.coderabbit.yaml` eller `.coderabbit.config.ts`. Migrera enligt CodeRabbits aktuella V3-guide och validera den effektiva konfigurationen innan den används. Skapa inte en repo-konfigurationsfil enbart för att styra granskningskvoten: kvotfortsättning är en organisationsinställning för fakturering, inte ett V3-alternativ i repo-YAML.

Dessa publika repos har färre än 10 stjärnor och får därför ingen automatisk CodeRabbit-granskning. Starta en manuell granskning med antingen kryssrutan Trigger review i statuskommentaren eller kommentaren @coderabbitai review. Kommentaren granskar endast commits som pushats efter föregående granskning; använd @coderabbitai full review för att granska hela ändringsmängden. Utgå inte från att Ready-status startar granskningen. Bind auto-merge till den granskade SHA:n med --match-head-commit och pusha inte efter aktivering. Om automatisk granskning blir tillgänglig senare, undvik inkrementella granskningar vid varje push så att ett färdigt PR-arbete inte förbrukar onödiga granskningshändelser. Kontrollera effektiv konfiguration med @coderabbitai configuration.

Den inkluderade kvoten gäller per utvecklare och fylls på rullande. Adaptiva fair-use-gränser kan sänka påfyllningen per timme; granskningskvittot och `@coderabbitai rate limit` visar aktuell takt och återstående granskningar. Se CodeRabbits dokumentation om [granskningskvoter](https://docs.coderabbit.ai/management/rate-limits.md) och [användningsbaserade granskningar](https://docs.coderabbit.ai/management/usage-based-addon.md) för detaljer om fortsättning och fakturering.

Status- och förloppsmeddelanden är endast information. De gör inte en överhoppad eller kvotbegränsad granskning till en genomförd granskning. Verifiera alltid själva granskningen innan auto-merge aktiveras.

### Processdiagram

~~~mermaid
flowchart TD
    A[Featuregren] --> B[Draft-PR mot main]
    B --> C[Lokala tester samt kod- och säkerhetsgranskning]
    C --> D{Är fynden åtgärdade?}
    D -- Nej --> C
    D -- Ja --> E[Markera Ready for review]
    E --> F{Är CodeRabbit-granskningen klar?}
    F -- Nej --> G{Är kvoten slut?}
    G -- Ja --> H[Kontrollera kvot och invänta påfyllning]
    H --> I[Starta en granskning när kapacitet finns]
    I --> F
    G -- Nej --> J[Undersök saknad eller överhoppad granskning]
    J --> F
    F -- Ja --> K[Kräver fynden en ny commit?]
    K -- Ja --> X[Återgå till Draft; åtgärda och validera lokalt]
    X --> D
    K -- Nej --> L{Ägarens godkännande, obligatoriska kontroller och mänskliga godkännanden klara?}
    L -- Nej --> N[Vänta; auto-merge är av]
    N --> L
    L -- Ja --> M[Aktivera auto-merge med granskad SHA]
    M --> O[GitHub squash-mergar PR:en]
    O --> P[GitHub tar bort den mergade grenen]
    P --> Q[Upptäcks ett fel senare?]
    Q -- Ja --> R[Öppna en ny korrigerande PR]
    Q -- Nej --> S[Fortsätt utvecklingen]
~~~

## Arbetsflöden

### Rust-CI

.github/workflows/ci.yml körs för alla pull requests mot dev eller main, även för ändringar som bara berör Markdown eller dokumentation, så den obligatoriska build-kontrollen alltid rapporteras. Draft-PR:er förbrukar ingen runner eftersom build-jobbet hoppas över tills PR:en är Ready for review. Dokumentationsändringar som matchar .github/workflows/docs.yml kör dessutom det separata docs-build-jobbet; zensical.toml utlöser båda arbetsflödena. Rust-CI kör:

- cargo fmt --all -- --check
- cargo clippy --all-targets --all-features -- -D warnings
- cargo test --all-targets --all-features

Rust installeras från Ubuntu APT utan versionslåsning av paket. Något separat build-steg finns inte: Clippy och testkommandot kompilerar målen.

### Dokumentation

.github/workflows/docs.yml bygger webbplatsen för dokumentations-PR:er mot dev eller main när de öppnas, uppdateras, återöppnas, riktas om mot dev eller main, eller markeras Ready for review. Ändringar som bara gäller titel eller beskrivning startar inget bygge. Draft-PR:er hoppas över; när en dokumentations-PR markeras Ready startar valideringen utan att en ny push behövs. En push till main bygger webbplatsen och publicerar den på GitHub Pages endast om minst en sökväg i workflow-filens push-filter har ändrats; pushar som bara ändrar källkod utanför filtret publicerar inte om webbplatsen. Python 3.14 och venv installeras från Ubuntu APT med major.minor-pinnar på Ubuntu 26.04 LTS; Ubuntu 24.04 tillhandahåller inte dessa Python 3.14-paket; Zensical 0.1.6 och dess pinnade beroenden installeras från PyPI i den isolerade `.venv-docs`. Pages-artefakten laddas endast upp för publiceringskörningen.

### Release Please

.github/workflows/release-please.yml körs vid pushar till main. Det underhåller release-PR:en med Conventional Commits. När release-PR:en mergas skapas versionstaggen och GitHub-releasen. Projektet publiceras inte till crates.io.

## Automatisering för beroendebotar

Dependabot- och Renovate-PR:ar godkänns automatiskt av `.github/workflows/dependabot-automerge.yml`. Dependabot aktiverar GitHubs auto-merge med squash för uppdateringar som inte är SemVer-major. Major-uppdateringar lämnas manuella.

Renovate använder repots `renovate.json`. Minor- och patchuppdateringar använder PR-baserad auto-merge med squash när obligatoriska kontroller och godkännanden är uppfyllda. Major-uppdateringar lämnas manuella. Renovate uppdaterar sina PR-grenar när de ligger efter målgrenen genom `rebaseWhen: behind-base-branch`.

Dependabots inbyggda rebase-funktion är fortsatt aktiverad (standardbeteendet). Den uppdaterar beroende-PR:ar när beroendeversioner ändras eller konflikter uppstår, men garanterar inte en omedelbar rebase vid varje push till målgrenen. Renovates uttryckliga inställning hanterar det fallet. Ingen av botarna får kringgå branch protection eller obligatoriska statuskontroller.

## Beroenden och låsning av actions

Dependabot uppdaterar Cargo-beroenden, de pinnade Python-kraven för Zensical och GitHub Actions varje vecka, med sju dagars cooldown. Minor- och patchuppdateringar grupperas.

Workflow-actions använder valda release-taggar; upplösta commit-SHA:er registreras i .github/workflows/actions.lock. Låsfilen genereras med gh actions-lock; redigera den inte för hand.
