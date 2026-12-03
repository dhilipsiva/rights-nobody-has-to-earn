// SPDX-License-Identifier: MIT OR Apache-2.0

//! Claim-type discipline, where it is mechanical.
//!
//! The derived text carries no figures at all — that is the counted-claims
//! rule. The argued text does, as hand-written prose: Part V, and since ruling
//! D2 the one labelled argument section that may close each derived chapter.
//! Every figure there rests on a registry entry. This binds the two together by
//! name, so a case cannot be argued in the book without a source in the
//! registry, and a source cannot be dropped from the registry while the book
//! still leans on it.
//!
//! Ruled 2026-09-15 under delegated approval: Part V's figures **stay
//! hand-written**, and traceability is this binding rather than inline registry
//! ids. Inline ids would put machinery into an exempt element whose whole point
//! is that it reads as argument, and the handful of figures does not justify a
//! rendering step. Build that step only when a consumer needs it.

use super::*;
use regex::Regex;
use serde_json::Value;
use std::collections::BTreeSet;

/// The book's argued text, read from the manifest: Part V's chapters, each
/// Part's labelled opening case and every derived chapter's argument section,
/// whitespace-normalised so a binding does not break when a line is rewrapped.
fn argued_text(context: &Context) -> String {
    let contents = contents::Contents::load(context).expect("manifest");
    let mut text = String::new();
    // Ruling D3 lets documented cases appear in the opening note, the Part
    // openers and the argument sections as well as Part V, so all of them are
    // argued text here.
    let opening = std::iter::once("book-1/00-opening-note.md".to_owned());
    for path in opening
        .chain(contents.part_v().expect("Part V"))
        .chain(contents.openers())
    {
        text.push_str(&context.read(&path).expect("argued input"));
        text.push('\n');
    }
    for path in contents.derived() {
        let chapter = context.read(&path).expect("chapter");
        let (_, argued) = contents::split_argument(&chapter)
            .unwrap_or_else(|problem| panic!("{path}: {problem}"));
        text.push_str(argued);
        text.push('\n');
    }
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Each historical case Part V argues from, the registry entry it rests on, and
/// a figure or name that must still be in the prose. Both directions matter:
/// the entry must exist, and the prose must still be making the claim.
/// Part V's figures, each bound to the registry entry that carries it and to a
/// phrase that must still be in the prose. Both directions matter: a figure
/// cannot lose its source, and a source cannot be dropped while the book still
/// leans on it. One source may carry several figures — Tanzania's relocation
/// count and Mondragon's headcount are not one claim each — so the rows are
/// keyed by case, not by entry.
const TRACED: [(&str, &str, &str); 177] = [
    (
        "the aftermath of a structural order, in Chapter 30",
        "grootboom-2020-unbuilt-house",
        "phase four of a ten-phase housing development",
    ),
    (
        "structural remedies' record, in Chapter 30",
        "sabel-simon-2004-destabilization-rights",
        "too early to say how well American structural remedies work",
    ),
    (
        "the Jharkhand order in the opening",
        "dreze-2017-cancelled-cards",
        "linked to Aadhaar, the national biometric identity number",
    ),
    (
        "the family's account in the opening",
        "santoshi-kumari-2017",
        "died asking for rice",
    ),
    (
        "the Part V opening case",
        "grootboom-2008-death-mail-and-guardian",
        "still homeless and penniless",
    ),
    (
        "the Wallacedene housing after the judgment",
        "grootboom-2020-unbuilt-house",
        "phase four of a ten-phase housing",
    ),
    (
        "the Wallacedene eviction",
        "grootboom-2000-eviction-facts",
        "510 children and 390 adults",
    ),
    (
        "the Part IV opening case",
        "hussainara-khatoon-1979",
        "though named nowhere in the Constitution",
    ),
    (
        "the Part III opening case",
        "adm-jabalpur-1976",
        "brooding spirit of the law",
    ),
    (
        "the Forty-fourth Amendment",
        "india-44th-amendment-1978-art359",
        "on a secure footing",
    ),
    (
        "the Dutch childcare-benefits opening case",
        "nl-ongekend-onrecht-2020",
        "no hardship clause",
    ),
    (
        "Grootboom's declaratory order",
        "grootboom-2000-reasonableness",
        "It ordered housing for nobody",
    ),
    ("Owen's New Harmony", "harrison-1969-owen", "New Harmony"),
    ("the kibbutzim", "abramitzky-kibbutz", "270 communities"),
    (
        "the kibbutz salary reform",
        "abramitzky-kibbutz",
        "three in four kibbutzim",
    ),
    (
        "China losing the right to leave",
        "lin-1990-collectivization",
        "until 1958",
    ),
    (
        "the Norwegian incarceration study",
        "bhuller-2020-incarceration-recidivism-employment",
        "judge they happened",
    ),
    (
        "punishment and continued polity membership",
        "pratt-2008-scandinavian-exceptionalism",
        "continuing members of the polity",
    ),
    (
        "collateral legal restrictions after conviction",
        "chin-2012-new-civil-death",
        "collateral legal restrictions on voting, employment, housing and public assistance",
    ),
    (
        "the Bihar undertrials",
        "hussainara-khatoon-1979",
        "three to ten years",
    ),
    (
        "Robodebt",
        "robodebt-royal-commission-2023",
        "crude and cruel",
    ),
    (
        "the Dutch childcare-benefits affair",
        "nl-ongekend-onrecht-2020",
        "childcare-benefits affair",
    ),
    (
        "the SyRI judgment",
        "syri-hague-district-court-2020",
        "SyRI",
    ),
    (
        "Switzerland's chambers",
        "swiss-constitution-1999-federal-council-council-of-states",
        "Council of States",
    ),
    ("Uruguay's colegiado", "uruguay-colegiado-1952", "1966"),
    (
        "New Zealand's resident vote",
        "nz-electoral-act-1993-s74",
        "New Zealand",
    ),
    (
        "Chile's resident vote",
        "chile-constitution-art14-foreign-residents-2025",
        "ten uninterrupted years",
    ),
    (
        "the German budget ruling",
        "bverfg-2023-second-supplementary-budget-2021",
        "supplementary budget",
    ),
    (
        "Colombia's displacement judgment",
        "colombia-t025-2004-displacement",
        "unconstitutional state of affairs for internally displaced",
    ),
    ("ADM Jabalpur", "adm-jabalpur-1976", "habeas corpus"),
    (
        "Kesavananda Bharati",
        "kesavananda-bharati-1973",
        "basic structure",
    ),
    ("Mondragon", "mondragon-2025", "1956"),
    (
        "Mondragon's reported pay scale",
        "mondragon-2021-pay-range",
        "six to one",
    ),
    (
        "the corporate pay comparison",
        "epi-2026-ceo-pay-ratio",
        "325-to-1",
    ),
    ("Kerala's People's Plan", "kerala-peoples-plan", "1996"),
    (
        "Kerala's trained facilitators",
        "kerala-peoples-plan",
        "100,000 people",
    ),
    ("Cybersyn", "medina-2011-cybersyn", "existing telex network"),
    (
        "Jharkhand card cancellations",
        "dreze-2017-cancelled-cards",
        "mass cancellation of ration cards",
    ),
    (
        "the Jharkhand experimental study",
        "muralidharan-2025-lost-access",
        "one and a half and two million",
    ),
    (
        "Santoshi Kumari's death",
        "santoshi-kumari-2017",
        "Santoshi Kumari",
    ),
    (
        "the democracy/wellbeing narrowing",
        "vdem-2026-democracy-happiness-partial",
        "0.5 to about 0.2",
    ),
    (
        "the regime-group comparison",
        "vdem-2026-regime-ladder-steps",
        "closed and electoral autocracies",
    ),
    (
        "the exploratory dispersion calculation",
        "vdem-2026-floor-claim-instrument-fragile",
        "negative after income",
    ),
    (
        "the causal-control qualification",
        "cinelli-forney-pearl-controls",
        "Cinelli, Forney and Pearl",
    ),
    (
        "the comparison of significance labels",
        "gelman-stern-2006-significance",
        "Gelman and Stern",
    ),
    (
        "the significance guidance",
        "asa-2016-p-values",
        "American Statistical Association",
    ),
    (
        "constructive replacement with a Chancellor",
        "german-basic-law-constructive-replacement",
        "Germany's Basic Law",
    ),
    (
        "a bounded emergency derogation framework",
        "iccpr-article-4-derogation",
        "International Covenant on Civil and Political Rights",
    ),
    (
        "the legal-identity target",
        "sdg-target-16-9-legal-identity-2015",
        "Target 16.9",
    ),
    (
        "the 1954 statelessness convention",
        "stateless-persons-convention-1954",
        "The 1954 Convention",
    ),
    (
        "the 1961 statelessness convention",
        "statelessness-reduction-convention-1961",
        "the 1961 Convention",
    ),
    (
        "the Aadhaar Act's section 7",
        "aadhaar-act-2016-s7",
        "section 7 of the Aadhaar Act",
    ),
    (
        "the genuine cancelled cards",
        "muralidharan-2025-genuine-cards",
        "88 per cent",
    ),
    (
        "Robodebt's refunds",
        "robodebt-royal-commission-2023",
        "381,000",
    ),
    (
        "automated punishment of the poor",
        "eubanks-2018-automating-inequality",
        "Virginia Eubanks",
    ),
    (
        "contextual integrity",
        "nissenbaum-2004-contextual-integrity",
        "contextual integrity",
    ),
    (
        "privacy in context",
        "nissenbaum-2010-privacy-in-context",
        "Helen Nissenbaum",
    ),
    (
        "purpose limitation",
        "gdpr-2016-art-5-1-b-purpose-limitation",
        "further processing incompatible",
    ),
    (
        "solely automated decisions",
        "gdpr-2016-art-22-automated-decisions",
        "based solely on automated processing",
    ),
    (
        "Shue's basic rights",
        "shue-1980-basic-rights",
        "Henry Shue",
    ),
    (
        "Eide's three levels",
        "eide-1987-right-to-food-study",
        "respect, protect and fulfil the right to food",
    ),
    (
        "the food comment",
        "cescr-gc12-1999-right-to-food",
        "General Comment 12",
    ),
    (
        "the minimum core",
        "cescr-gc3-1990-minimum-core",
        "General Comment 3",
    ),
    (
        "adequate housing",
        "cescr-gc4-adequate-housing-1991",
        "security of tenure",
    ),
    (
        "health's four elements",
        "cescr-gc14-health-aaaq-2000",
        "availability, accessibility, acceptability and quality",
    ),
    (
        "an unconditional basic income",
        "van-parijs-vanderborght-2017-basic-income",
        "Van Parijs",
    ),
    (
        "Finland's experiment",
        "kangas-2020-finnish-bi",
        "evaluated its wellbeing and employment effects officially",
    ),
    (
        "the Rajasthan public hearings",
        "goetz-jenkins-mkss-jan-sunwai-2007",
        "Mazdoor Kisan Shakti Sangathan",
    ),
    (
        "the social audit rules",
        "mgnrega-audit-of-schemes-rules-2011",
        "muster rolls",
    ),
    (
        "the right-to-food orders",
        "pucl-right-to-food-order-2001",
        "right-to-food case",
    ),
    (
        "the food schemes by interim order",
        "pucl-right-to-food-order-2001",
        "eight food and social-security schemes",
    ),
    (
        "Sen's entitlement shift",
        "sen-1981-poverty-and-famines",
        "individual and household entitlements",
    ),
    (
        "O'Neill and public action on food",
        "dreze-sen-1989-hunger-public-action",
        "without a bearer who owes it is mockery",
    ),
    (
        "the complete lives system",
        "persad-2009-complete-lives-system",
        "complete lives system",
    ),
    (
        "Covid-19 allocation",
        "emanuel-2020-covid-allocation",
        "During Covid-19",
    ),
    (
        "Alabama's ventilator criteria",
        "hhs-ocr-alabama-ventilator-2020",
        "ventilator-triage criteria",
    ),
    (
        "a disclosed lottery",
        "elster-1989-solomonic-judgements",
        "Jon Elster",
    ),
    (
        "Eide's 1987 study",
        "eide-1987-right-to-food-study",
        "Eide's 1987 study",
    ),
    (
        "Treatment Action Campaign",
        "tac-no2-2002-nevirapine",
        "Treatment Action Campaign",
    ),
    ("Mazibuko", "mazibuko-2009-water-quantity", "In Mazibuko"),
    (
        "weak-form review",
        "tushnet-2008-weak-courts",
        "weak-form review",
    ),
    (
        "the case against judicial review",
        "waldron-2006-case-against-judicial-review",
        "Jeremy Waldron",
    ),
    (
        "the minimum core defended",
        "bilchitz-2007-minimum-core",
        "David Bilchitz",
    ),
    (
        "destabilization rights",
        "sabel-simon-2004-destabilization-rights",
        "Charles Sabel and William Simon",
    ),
    (
        "freedom as non-domination",
        "pettit-1997-republicanism",
        "even if the other never actually does",
    ),
    (
        "control over those in power",
        "pettit-2012-on-the-peoples-terms",
        "equally in a form of control over those in power",
    ),
    (
        "the privacy judgment",
        "puttaswamy-privacy-2017",
        "Article 21",
    ),
    (
        "the Siracusa limitation tests",
        "siracusa-principles-1984",
        "leave the burden of justification with the State",
    ),
    (
        "proportionality's four stages",
        "barak-2012-proportionality",
        "minimal impairment of the right",
    ),
    (
        "the forced-labour definition",
        "ilo-c029-forced-labour-1930",
        "work exacted under the menace of a penalty",
    ),
    (
        "minimum services in strikes",
        "ilo-cfa-compilation-2018-minimum-services",
        "confines minimum services to what is strictly necessary",
    ),
    (
        "the employment relationship",
        "ilo-r198-employment-relationship-2006",
        "however a contract describes it",
    ),
    (
        "the Uber drivers",
        "uber-v-aslam-2021-uksc-5",
        "the agreement Uber drafted",
    ),
    (
        "reciprocity and work conditions",
        "white-2003-civic-minimum",
        "tie income-requiring functionings to a willingness to work",
    ),
    (
        "Germany's subsistence minimum",
        "bverfg-2010-hartz-iv-subsistence-minimum",
        "cannot obtain the means from work, property or others",
    ),
    (
        "Germany's sanctions ruling",
        "bverfg-2019-benefit-sanctions",
        "larger cuts and complete withdrawal incompatible with the Basic Law",
    ),
    (
        "the audit of benefit sanctions",
        "nao-2016-benefit-sanctions",
        "management priorities and staff discretion",
    ),
    (
        "the welfare conditionality study",
        "dwyer-2018-welfare-conditionality-final",
        "reliance on charity and worsened ill health",
    ),
    (
        "the new utilities",
        "rahman-2018-new-utilities",
        "public-utility framework of firewalling",
    ),
    (
        "the gatekeeper designation",
        "eu-dma-2022-gatekeepers",
        "without a finding of dominance",
    ),
    (
        "the debt brake",
        "german-basic-law-debt-brake-2009",
        "a Bundestag majority with an amortisation plan",
    ),
    (
        "the climate fund ruling",
        "bverfg-2023-second-supplementary-budget-2021",
        "unused pandemic emergency borrowing authority",
    ),
    (
        "discrimination by operation",
        "griggs-v-duke-power-1971",
        "does not redeem",
    ),
    (
        "intersectionality",
        "crenshaw-1989-demarginalizing",
        "DeGraffenreid",
    ),
    (
        "reasonable accommodation",
        "crpd-2006-reasonable-accommodation",
        "counts its denial as discrimination",
    ),
    (
        "the admissions ruling",
        "sffa-v-harvard-2023",
        "lacked meaningful end points",
    ),
    (
        "the reservations ruling",
        "indra-sawhney-1992",
        "creamy layer",
    ),
    (
        "the Dutch climate ruling",
        "urgenda-hoge-raad-2019",
        "even one that materialises only later",
    ),
    (
        "the state's environmental duty",
        "german-basic-law-article-20a-2002",
        "a state duty that confers no individual right",
    ),
    (
        "the German climate order",
        "bverfg-2021-climate-order-intertemporal-freedom",
        "future generations hold no fundamental rights now",
    ),
    (
        "the Stern Review",
        "stern-review-2006-economics-climate-change",
        "now and forever",
    ),
    (
        "Nordhaus's reply to Stern",
        "nordhaus-2007-review-of-stern",
        "market interest and savings rates",
    ),
    (
        "the Welsh commissioner",
        "wales-future-generations-act-2015",
        "a body may depart for good reason",
    ),
    (
        "the Hungarian commissioner",
        "hungary-future-generations-ombudsman-2008",
        "described its statements as not binding",
    ),
    (
        "direct duties to animals",
        "korsgaard-2018-fellow-creatures",
        "duties regarding animals are only indirect",
    ),
    (
        "the EU animal-welfare clause",
        "tfeu-2012-article-13-animal-welfare",
        "religious rites, cultural traditions and regional heritage",
    ),
    (
        "the UK sentience committee",
        "uk-animal-welfare-sentience-act-2022",
        "cephalopod molluscs and decapod crustaceans",
    ),
    (
        "the sentience review",
        "birch-2021-cephalopod-decapod-sentience",
        "as sentient for the purposes of welfare law",
    ),
    (
        "the laboratory-animal directive",
        "eu-directive-2010-63-three-rs",
        "without live animals is used wherever possible",
    ),
    (
        "the three Rs, in the animal chapter",
        "russell-burch-1959-three-rs",
        "Russell and Burch set out in 1959",
    ),
    (
        "legal capacity for disabled people",
        "crpd-2006-article-12",
        "as brief as possible and regularly reviewed",
    ),
    (
        "the best interpretation",
        "crpd-gc1-2014-legal-capacity",
        "the best interpretation of them replaces a determination of best interests",
    ),
    (
        "the child's views",
        "crc-1989-article-12",
        "presume that a child can form views",
    ),
    (
        "best-interests decision-making",
        "mental-capacity-act-2005-best-interests",
        "by reasonably believing the act serves those interests",
    ),
    (
        "the enforcement firewall",
        "crepeau-hastie-2015-firewall",
        "prohibiting social service providers from sharing the personal data",
    ),
    (
        "disenfranchised resident workers",
        "lopez-guerra-2014-disenfranchisement",
        "disenfranchised underclass governed without voice",
    ),
    (
        "Chile's ten-year residence vote",
        "chile-constitution-art14-foreign-residents-2025",
        "counted from permanent residence",
    ),
    (
        "external protections",
        "kymlicka-1995-multicultural-citizenship",
        "internal restriction",
    ),
    (
        "the paradox of accommodation",
        "shachar-2001-multicultural-jurisdictions",
        "sanctioned violations within it",
    ),
    (
        "the state's right to exclude",
        "wellman-2008-immigration-freedom-of-association",
        "presumptive right to exclude outsiders",
    ),
    (
        "non-refoulement's exceptions",
        "refugee-convention-1951-article-33",
        "convicted of a particularly serious crime",
    ),
    (
        "the Saramaka consent standard",
        "saramaka-v-suriname-2007",
        "large-scale projects with a major impact",
    ),
    (
        "consultation under ILO C169",
        "ilo-c169-1989-consultation-consent",
        "relocation proceed through national procedures",
    ),
    (
        "retaliation against reporters",
        "gbes-retaliation-rates",
        "across the ten countries surveyed",
    ),
    (
        "the whistleblower burden reversal",
        "eu-whistleblower-directive-2019-art21-5",
        "rested on duly justified grounds",
    ),
    (
        "Uruguay's collegial executive, in the public-power chapter",
        "uruguay-colegiado-1952",
        "rather than the collegial form",
    ),
    (
        "Switzerland's Federal Council",
        "swiss-constitution-1999-federal-council-council-of-states",
        "seven-member Federal Council decides as a collegial body",
    ),
    (
        "the constructive vote of no confidence",
        "german-basic-law-constructive-replacement",
        "elect a successor when it withdraws confidence",
    ),
    (
        "veto players and the status quo",
        "tsebelis-money-1997-bicameralism",
        "makes the status quo harder to change",
    ),
    (
        "leaving without negotiation",
        "quebec-secession-reference-1998",
        "no right to leave unilaterally",
    ),
    (
        "judicial appointments",
        "scaora-v-union-of-india-njac-2015",
        "collegium system of judicial appointment operative again",
    ),
    (
        "prisoners' vote in South Africa",
        "august-v-electoral-commission-1999",
        "arrangements for eligible prisoners to register and vote",
    ),
    (
        "the municipal vote in the EU",
        "eu-municipal-vote-tfeu22-dir-94-80-1994",
        "on the same conditions as its nationals",
    ),
    (
        "the blanket prisoner ban",
        "hirst-v-uk-no2-2005",
        "left the choice of means to the State",
    ),
    (
        "prisoners serving two years or more",
        "sauve-v-canada-2002",
        "prisoners serving two years or more",
    ),
    (
        "the blanket exclusion in South Africa",
        "minister-home-affairs-v-nicro-2004",
        "wholly inadequate information",
    ),
    (
        "the social credit system",
        "merics-2021-social-credit",
        "fragmented and mostly regulatory",
    ),
    (
        "blocked travel purchases",
        "state-council-2014-plan",
        "17.5 million times",
    ),
    (
        "Weimar's Article 48",
        "weimar-constitution-1919-art48",
        "could demand their revocation",
    ),
    (
        "derogation under the Covenant",
        "iccpr-article-4-derogation",
        "certain rights non-derogable and notification required",
    ),
    (
        "the supermajoritarian escalator",
        "ackerman-2004-emergency-constitution",
        "prevent normalisation",
    ),
    (
        "rule-of-law-lite emergency risk",
        "gross-ni-aolain-2006-law-in-times-of-crisis",
        "rule-of-law-*lite*",
    ),
    (
        "the writ in the opening case",
        "adm-jabalpur-1976",
        "the writ survived while the standing to ask for it was suspended",
    ),
    (
        "restorative justice conferencing",
        "strang-2013-restorative-justice-conferencing",
        "more satisfied with how their cases were handled",
    ),
    (
        "limits on amendment",
        "roznai-2017-unconstitutional-amendments",
        "comparative study of amendment limits",
    ),
    (
        "the eternity clause",
        "german-basic-law-1949-article-79-3",
        "a democratic and social federal state under the rule of law",
    ),
    (
        "the basic structure, in the amendment chapter",
        "kesavananda-bharati-1973",
        "alter the Constitution's basic structure",
    ),
    (
        "the second re-election referendum",
        "colombia-cc-c-141-2010",
        "alternation in office and the separation of powers",
    ),
    (
        "abusive constitutionalism",
        "landau-2013-abusive-constitutionalism",
        "probably did prevent a significant erosion of democracy",
    ),
    (
        "the case against strong review, in the amendment chapter",
        "waldron-2006-case-against-judicial-review",
        "judges should not strike down their laws",
    ),
    (
        "the endurance of constitutions",
        "elkins-ginsburg-melton-2009-endurance-of-constitutions",
        "amendment ease is a strong predictor of longevity",
    ),
    (
        "collateral consequences reformed",
        "ccca-2010-collateral-consequences-act",
        "certificate of restoration of rights",
    ),
    (
        "the Mandela Rules",
        "nelson-mandela-rules-2015",
        "not to aggravate the suffering inherent in that loss",
    ),
    (
        "the speedy-trial holding, in the prisoner chapter",
        "hussainara-khatoon-1979",
        "people held for years untried",
    ),
    (
        "punishment and polity membership in Ch 26",
        "pratt-2008-scandinavian-exceptionalism",
        "dangerous outsiders whose status is forfeited",
    ),
    (
        "Norway's random judges, in the confinement chapter",
        "bhuller-2020-incarceration-recidivism-employment",
        "no significant change in reoffending",
    ),
    (
        "decarceration",
        "davis-2003-are-prisons-obsolete",
        "electronically monitored house arrest",
    ),
    (
        "US prison expansion and laws guaranteeing their size",
        "gilmore-2007-golden-gulag",
        "proliferation of laws to guarantee their present size",
    ),
    (
        "national preventive mechanisms",
        "opcat-2002-national-preventive-mechanisms",
        "forbids sanctions against anyone for giving them information",
    ),
    (
        "national human rights institutions",
        "paris-principles-1993",
        "appointed by an official act for a set term",
    ),
    (
        "planetary boundaries",
        "rockstrom-2009-safe-operating-space",
        "nine planetary boundaries",
    ),
    (
        "the all-affected principle",
        "goodin-2007-all-affected-interests",
        "virtually everyone would vote on virtually everything",
    ),
    (
        "the Council of States",
        "swiss-constitution-1999-federal-council-council-of-states",
        "whatever their populations",
    ),
    (
        "animals in political theory",
        "donaldson-kymlicka-2011-zoopolis",
        "liminal animals living among people as denizens",
    ),
    (
        "capabilities for animals",
        "nussbaum-2023-justice-for-animals",
        "flourish in their own characteristic ways",
    ),
    (
        "jallikattu in 2014",
        "awbi-v-nagaraja-2014",
        "read the internationally recognised five freedoms into it",
    ),
    (
        "jallikattu in 2023",
        "awbi-v-union-of-india-2023",
        "the Constitution recognises no fundamental right for animals",
    ),
];

fn registry(context: &Context) -> Value {
    serde_json::from_str(&context.read("registry/claims.json").expect("registry"))
        .expect("registry parses")
}

#[test]
fn every_part_v_figure_rests_on_a_registry_entry() {
    let context = Context::discover().expect("repository");
    // Match against whitespace-normalised prose: these phrases sit across line
    // wraps, and a binding that broke on rewrapping would be noise, not a check.
    let prose = argued_text(&context);
    let registry = registry(&context);
    let ids: Vec<&str> = registry["claims"]
        .as_array()
        .expect("claims")
        .iter()
        .filter_map(|claim| claim["id"].as_str())
        .collect();
    for (case, id, figure) in TRACED {
        assert!(
            ids.contains(&id),
            "Part V argues from {case} but the registry has no '{id}'. A figure \
             in an exempt element still needs a source."
        );
        assert!(
            prose.contains(figure),
            "the registry still carries '{id}' for {case}, but no argued text \
             says '{figure}' — neither Part V nor an argument section. Either \
             the prose changed and this binding is stale, or the entry is now \
             unused."
        );
    }
    // One source may legitimately carry several of Part V's figures, so the
    // rows are keyed by case and figure rather than by entry. What must never
    // collapse is a row onto another row: that is a copy-paste, not a shared
    // source.
    let distinct: BTreeSet<(&str, &str)> = TRACED
        .iter()
        .map(|(case, _, figure)| (*case, *figure))
        .collect();
    assert_eq!(
        distinct.len(),
        TRACED.len(),
        "two of Part V's traced figures collapsed onto the same case and phrase"
    );
}

/// A source the reader cannot open is not a source. Every registry entry Part V
/// argues from must carry a locator — a URL or a DOI — in its `source` field.
/// This is what makes "every named study has a usable primary-source URL" a
/// check rather than a promise; it says nothing about whether the locator
/// resolves today, which is a network fact no test here can establish.
#[test]
fn every_traced_source_carries_a_locator_a_reader_can_follow() {
    let context = Context::discover().expect("repository");
    let registry = registry(&context);
    let claims = registry["claims"].as_array().expect("claims");
    let ids: BTreeSet<&str> = TRACED.iter().map(|(_, id, _)| *id).collect();
    for id in ids {
        let entry = claims
            .iter()
            .find(|claim| claim["id"].as_str() == Some(id))
            .unwrap_or_else(|| {
                panic!("Part V argues from '{id}' and the registry has no such entry")
            });
        let source = entry["source"].as_str().unwrap_or_default();
        assert!(
            source.contains("http") || source.contains("doi:"),
            "registry entry '{id}' backs a figure in Part V but gives the reader \
             no locator: its source field carries neither a URL nor a DOI, so \
             the only path to the evidence is knowing where to look."
        );
    }
}

#[test]
fn the_derived_chapters_still_carry_no_figures() {
    let context = Context::discover().expect("repository");
    let number = Regex::new(r"(?:^|[^A-Za-z0-9_.\-])\d[\d,]*(?:\.\d+)?").unwrap();
    let reference = Regex::new(r"(?i)\b(?:chapters?|articles?)\s+\d+[a-z]?|\bv0\.\d+\b").unwrap();
    // This guards the DIGIT half of the counted-claims rule, which is exact and
    // currently at zero. It does not guard the spelled-out half, and pretending
    // otherwise would be worse than the gap: measured 2026-09-15, the derived
    // chapters contain 60 uses of a cardinal beside an inventory noun — "two
    // witnesses", "three routes", "one person's word" — and every one of them
    // states a RULE rather than counting the record's contents. The banned
    // shape is "four people have shelter", and the difference from "it takes two
    // auditors" is semantic. An allowlist of 60 sentences would rot faster than
    // the prose. The spelled-out half is prose review.
    // The derived set is the manifest's, not a count: `reference_integrity_tests`
    // proves the manifest and the directory agree, so a chapter on disk that the
    // manifest does not know fails there rather than here.
    // An argument section (ruling D2) is argued text and may cite a year or a
    // figure with its registry source; the check reads the derived text before
    // it, which is every line up to the section's labelled heading.
    let files = contents::Contents::load(&context)
        .expect("manifest")
        .derived();
    assert!(!files.is_empty(), "the manifest lists no derived chapters");
    for path in files {
        let chapter = context.read(&path).expect("chapter");
        let (derived, _) = contents::split_argument(&chapter)
            .unwrap_or_else(|problem| panic!("{path}: {problem}"));
        for (index, line) in derived.lines().enumerate() {
            if line.starts_with("# ") || line.starts_with("{") {
                continue;
            }
            // A cross-reference is navigation, not a claim about the design.
            // `chapter 5` and `Article 1b` say where to look; they count nothing.
            let line = reference.replace_all(line, " ");
            assert!(
                !number.is_match(&line),
                "{path}:{}: a derived chapter carries a figure. Counts here have \
                 been wrong every time they were checked; state the rule that \
                 produces the count instead: {line}",
                index + 1
            );
        }
    }
}

/// Ruling D2 lets each derived chapter close with one labelled argument
/// section. Every derived chapter either has none or has exactly one, headed
/// `## Argument: …` and last, so the derived-text checks and the argued-text
/// bindings always read the text they are meant to.
#[test]
fn every_argument_section_is_labelled_single_and_last() {
    let context = Context::discover().expect("repository");
    for path in contents::Contents::load(&context)
        .expect("manifest")
        .derived()
    {
        let chapter = context.read(&path).expect("chapter");
        if let Err(problem) = contents::split_argument(&chapter) {
            panic!("{path}: {problem}");
        }
    }
    // Sabotage: a figure in derived text before the label still counts; the
    // same figure after the label does not.
    let (derived, argued) = contents::split_argument(
        "# A\n\nIt reached 1996 homes.\n\n## Argument: why\n\nIn 1996, I argue.\n",
    )
    .expect("well formed");
    assert!(derived.contains("1996") && argued.contains("1996"));
}

/// Every rule the method part quotes has to be a rule some file actually holds.
///
/// The part opens on a ground rule — the reader sees rules "exactly as they are
/// written in the files" — and that promise is mechanical, so it is checked
/// rather than trusted. It was not holding: the four standing roots were printed
/// with every variable stripped (`all : born() & ~public() -> person().`), which
/// is not a rule, is not what the source says, and had survived because nothing
/// looked. Rules the part shows in order to say they were REFUSED count too, and
/// they are held by the pin files that run the refusal — so a quoted refusal
/// cannot drift away from the refusal anybody can execute.
///
/// Scope, stated because the gap matters: this guards quoted RULES — a statement
/// opening `all ` and carrying an arrow. The vocabulary listings are set in
/// columns to fit the page and are deliberately outside it, as are the engine's
/// error messages and the pin excerpts.
#[test]
fn every_rule_the_method_part_quotes_is_a_rule_some_file_holds() {
    let context = Context::discover().expect("repository");
    let method = context.read("book-1/method.md").expect("method part");

    let mut quoted: Vec<String> = Vec::new();
    let mut fenced = false;
    let mut pending = String::new();
    for line in method.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            pending.clear();
            continue;
        }
        if !fenced {
            continue;
        }
        // Pin directives and verdict comments can precede a quoted rule.
        // They are not part of its statement and must not hide it from this
        // check. Once a rule starts, retain its wrapped continuation lines.
        if pending.is_empty() && !line.trim_start().starts_with("all ") {
            continue;
        }
        if !pending.is_empty() {
            pending.push(' ');
        }
        pending.push_str(line.trim());
        if pending.trim_end().ends_with('.') {
            let statement = normalise(&pending);
            if statement.starts_with("all ") && statement.contains("->") {
                quoted.push(statement);
            }
            pending.clear();
        }
    }
    assert!(
        quoted.len() >= 6,
        "the method part quotes {} rules, which is fewer than it has ever shown — \
         the extractor has stopped seeing them",
        quoted.len()
    );

    let mut sources = Vec::new();
    nibli_files(&context.path("book-1"), &mut sources);
    nibli_files(&context.path("tests"), &mut sources);
    assert!(
        sources.len() > 40,
        "the rule sweep found only {} files",
        sources.len()
    );
    let mut held: BTreeSet<String> = BTreeSet::new();
    for file in &sources {
        for line in std::fs::read_to_string(file).expect("nibli file").lines() {
            let line = line.trim();
            if line.starts_with('#') || !line.contains("->") {
                continue;
            }
            held.insert(normalise(line));
        }
    }

    let missing: Vec<&String> = quoted.iter().filter(|rule| !held.contains(*rule)).collect();
    assert!(
        missing.is_empty(),
        "the method part promises rules exactly as the files write them, and these \
         are in no file: {missing:#?}"
    );
}

fn normalise(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn nibli_files(dir: &std::path::Path, into: &mut Vec<std::path::PathBuf>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .expect("directory")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    entries.sort();
    for entry in entries {
        if entry.is_dir() {
            nibli_files(&entry, into);
        } else if entry.extension().is_some_and(|ext| ext == "nibli") {
            into.push(entry);
        }
    }
}

/// A boundary may say what it does not establish. It may not say it establishes
/// the opposite.
///
/// "This record does not establish that anybody was paid" and "this record
/// proves nobody was paid" are different claims, and only the first is true:
/// the record is silent, and nothing follows from silence. The second is the
/// closed-world fallacy this design refuses everywhere else — an absent fact
/// read as a negative finding — and it had reached four chapters' boundary
/// sections, which are precisely the places written to be scrupulous.
///
/// The shape this catches is `proves` followed by a CLAUSE beginning with a
/// negative. "proves nothing about the service" is a noun phrase and is fine;
/// "proves nothing was procured" is a negative finding and is not. The same for
/// "proves no fund exists" against "proves no civil identity".
#[test]
fn no_boundary_claims_a_negative_it_cannot_establish() {
    let context = Context::discover().expect("repository");
    // `proves nobody|nothing <word>`, where the word is not "about".
    let clause = Regex::new(r"(?i)\bproves\s+(?:that\s+)?(?:nobody|nothing)\s+(\w+)").unwrap();
    // `proves no <noun> <copula-or-event-verb>` — the verb is what makes it a clause.
    let copula = Regex::new(
        r"(?i)\bproves\s+(?:that\s+)?no\s+\w+\s+(?:was|were|is|are|exists|existed|moved|happened|occurred|arrived|reached)\b",
    )
    .unwrap();

    // A sentence that DENIES the proving is not making the claim. "Neither
    // device proves that nobody judges a person elsewhere" is correct and says
    // the opposite of "this record proves nobody was paid". The denial is
    // stripped before matching, on the same principle as the repair detector:
    // a rule beats a per-chapter allowlist, which would rot.
    let denies = Regex::new(
        r"(?i)\b(?:neither\s+\w+\s+proves|does not prove|do not prove|cannot prove|never proves)\b",
    )
    .unwrap();

    let offend = |text: &str| -> Option<String> {
        let owned = denies.replace_all(text, "denies").into_owned();
        let flat: &str = &owned;
        for caught in clause.captures_iter(flat) {
            if !caught[1].eq_ignore_ascii_case("about") {
                return Some(caught[0].to_owned());
            }
        }
        copula.find(flat).map(|m| m.as_str().to_owned())
    };

    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(context.path("book-1"))
        .expect("book-1")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
        .collect();
    files.sort();
    assert!(
        files.len() > 30,
        "the sweep found only {} inputs",
        files.len()
    );

    let mut found = Vec::new();
    for file in &files {
        let text = std::fs::read_to_string(file).expect("input");
        let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if let Some(hit) = offend(&flat) {
            found.push(format!("{}: {hit}", file.display()));
        }
    }
    assert!(
        found.is_empty(),
        "a boundary claims a negative finding where the record is silent. \
         Absence of evidence is not evidence of absence, and this design says so \
         everywhere else: {found:#?}"
    );

    // Sabotage: the exact sentences this was written for must still be caught.
    for hostile in [
        "a compensation concluded here proves nobody was paid",
        "the guarantee route proves no fund exists",
        "and proves that nothing was procured, delivered, restored or repaired",
        "A completed accommodation record proves no adjustment was provided",
    ] {
        assert!(
            offend(hostile).is_some(),
            "the detector stopped catching {hostile:?}"
        );
    }
    // And the legitimate noun-phrase forms must stay allowed.
    for fine in [
        "it proves nothing about the service that carried it",
        "the custody entry alone proves no home",
        "the temporary encounter handle proves no civil identity",
        "Neither device proves that nobody judges a person elsewhere",
        "this record does not prove that anybody was paid",
    ] {
        assert!(offend(fine).is_none(), "the detector now rejects {fine:?}");
    }
}

/// A derived chapter's pin file is where a reader checks the chapter, and its
/// comments quote the chapter beside the queries that test it. A quotation the
/// book no longer holds sends that reader to a sentence that is not there, so
/// every quotation in those comments must still occur in some reading input:
/// whitespace-normalised and case-folded, with an ellipsis standing for words
/// left out. Queries, `# =>` expectations and statements are not comments and
/// are not read.
#[test]
fn every_quotation_in_a_chapter_pin_comment_is_still_in_the_book() {
    let context = Context::discover().expect("repository");
    let contents = contents::Contents::load(&context).expect("manifest");
    let mut book = String::new();
    for file in contents.front.iter().chain(contents.back.iter()) {
        let matter = context
            .read(format!("book-1/{file}"))
            .expect("front or back matter");
        book.push_str(&matter);
        book.push('\n');
    }
    for path in contents.numbered().into_iter().chain(contents.openers()) {
        book.push_str(&context.read(&path).expect("reading input"));
        book.push('\n');
    }
    let book = fold(&book);
    let mut quotations = 0;
    let mut stale = Vec::new();
    for chapter in contents.derived() {
        let pins = format!("{}.pins.nibli", chapter.trim_end_matches(".md"));
        for quotation in comment_quotations(&context.read(&pins).expect("pin file")) {
            quotations += 1;
            if !book_holds(&book, &quotation) {
                stale.push(format!("{pins}: \"{quotation}\""));
            }
        }
    }
    assert!(
        quotations > 100,
        "the chapter pin comments quote the book only {quotations} times; \
         the extractor has stopped seeing them"
    );
    assert!(
        stale.is_empty(),
        "these pin-comment quotations are in no reading input. Quote the \
         chapter's current words, or say plainly what the pins test: {stale:#?}"
    );
}

#[test]
fn a_pin_comment_quoting_words_the_book_lacks_is_found() {
    let book = fold("The rules conclude each of those entitlements for her, and more.");
    // A quotation may run across comment lines and leave words out.
    let planted = "# \"The rules conclude each of those\n\
                   # entitlements … and more.\" beside \"words the book never held\"\n\
                   ? person(Bela).\n\
                   # => TRUE\n";
    let found: Vec<String> = comment_quotations(planted)
        .into_iter()
        .filter(|quotation| !book_holds(&book, quotation))
        .collect();
    assert_eq!(found, vec!["words the book never held".to_owned()]);
    // A quotation in a query or an expectation is not a comment.
    assert!(comment_quotations("? says(\"not a comment\").\n# => \"not one either\"\n").is_empty());
}

/// Straight quotes and apostrophes, one space, lower case.
fn fold(text: &str) -> String {
    text.replace(['\u{2018}', '\u{2019}'], "'")
        .replace(['\u{201c}', '\u{201d}'], "\"")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Every quotation of six characters or more in a pin file's comments, read a
/// comment paragraph at a time so that a quotation may span lines.
fn comment_quotations(pins: &str) -> Vec<String> {
    let quote = Regex::new(r#""([^"]{6,})"|“([^”]{6,})”"#).unwrap();
    let mut found = Vec::new();
    let mut paragraph = String::new();
    for line in pins.lines().chain(std::iter::once("")) {
        let line = line.trim();
        if line.starts_with('#') && !line.starts_with("# =>") {
            paragraph.push(' ');
            paragraph.push_str(line.trim_start_matches('#').trim());
            continue;
        }
        for caps in quote.captures_iter(&paragraph) {
            let quotation = caps.get(1).or_else(|| caps.get(2)).unwrap().as_str();
            found.push(normalise(quotation));
        }
        paragraph.clear();
    }
    found
}

/// Whether the book holds a quotation: every part of it between ellipses that
/// is longer than three characters occurs somewhere in the book.
fn book_holds(book: &str, quotation: &str) -> bool {
    let folded = fold(quotation);
    let parts: Vec<&str> = folded
        .split('…')
        .flat_map(|part| part.split("..."))
        .map(|part| part.trim_matches(|c: char| c.is_whitespace() || ".,;:".contains(c)))
        .filter(|part| part.chars().count() > 3)
        .collect();
    parts.iter().all(|part| book.contains(part))
}
