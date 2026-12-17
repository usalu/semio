//! 🕰️ Informational occupancy windows from DIN V 18599-10:2018-09 Annex A.

use semio_s_artifact_norm_din18599_model::OccupancyProfile;

/// 🗂️ The published occupancy window and localized identity of an Annex A profile.
pub struct OccupancySchedule {
    pub key: &'static str,
    pub table: &'static str,
    pub label_en: &'static str,
    pub label_de: &'static str,
    pub start_hour: u16,
    pub end_hour: u16,
    pub days_per_year: u16,
}

impl OccupancySchedule {
    /// 🌙 Daily occupancy hours, allowing a window that continues past midnight.
    pub const fn daily_hours(&self) -> u16 {
        if self.end_hour < self.start_hour {
            24 - self.start_hour + self.end_hour
        } else {
            self.end_hour - self.start_hour
        }
    }

    /// 🗓️ Scheduled annual occupancy hours from the daily window and usage days.
    pub fn annual_hours(&self) -> u32 {
        u32::from(self.daily_hours()) * u32::from(self.days_per_year)
    }
}

const fn schedule(key: &'static str, table: &'static str, label_en: &'static str, label_de: &'static str, start_hour: u16, end_hour: u16, days_per_year: u16) -> OccupancySchedule {
    OccupancySchedule { key, table, label_en, label_de, start_hour, end_hour, days_per_year }
}

/// 📘 Verified Annex A schedule entries in publication order.
pub const OCCUPANCY_SCHEDULES: [OccupancySchedule; 43] = [
    schedule("individualOffice2018", "A.1", "Private office", "Einzelbüro", 7, 18, 250),
    schedule("groupOffice2018", "A.2", "Shared office", "Gruppenbüro", 7, 18, 250),
    schedule("openPlanOffice2018", "A.3", "Open-plan office", "Großraumbüro", 7, 18, 250),
    schedule("meetingAndSeminar2018", "A.4", "Meeting or seminar room", "Sitzungs- oder Seminarraum", 7, 18, 250),
    schedule("serviceCounterHall2018", "A.5", "Public service counter hall", "Schalterhalle", 7, 18, 250),
    schedule("retail2018", "A.6", "Retail sales area", "Verkaufsfläche", 8, 20, 300),
    schedule("refrigeratedFoodRetail2018", "A.7", "Food retail with chilled stock", "Lebensmittelverkauf mit Kühlware", 8, 20, 300),
    schedule("schoolClassroom2018", "A.8", "Classroom or preschool group room", "Schul- oder Kita-Gruppenraum", 8, 15, 200),
    schedule("lectureHallAuditorium2018", "A.9", "Lecture hall or auditorium", "Hörsaal oder Auditorium", 8, 18, 150),
    schedule("patientBedroom2018", "A.10", "Patient bedroom", "Patientenzimmer", 0, 24, 365),
    schedule("hotelRoom2018", "A.11", "Hotel bedroom", "Hotelzimmer", 21, 8, 365),
    schedule("canteen2018", "A.12", "Canteen", "Kantine", 8, 15, 250),
    schedule("restaurant2018", "A.13", "Restaurant dining room", "Restaurantgastraum", 10, 24, 300),
    schedule("commercialKitchen2018", "A.14", "Commercial kitchen", "Gewerbeküche", 10, 23, 300),
    schedule("kitchenSupport2018", "A.15", "Kitchen preparation or storage", "Küchenvorbereitung oder -lager", 10, 23, 300),
    schedule("washrooms2018", "A.16", "Non-residential washrooms", "Sanitärbereich im Nichtwohngebäude", 7, 18, 250),
    schedule("otherOccupiedRoom2018", "A.17", "Other occupied room", "Sonstiger Aufenthaltsraum", 7, 18, 250),
    schedule("ancillaryRoom2018", "A.18", "Ancillary room without regular occupancy", "Nebenraum ohne regelmäßigen Aufenthalt", 7, 18, 250),
    schedule("circulation2018", "A.19", "Building circulation", "Verkehrsfläche", 7, 18, 250),
    schedule("storageTechnicalArchive2018", "A.20", "Storage, plant or archive room", "Lager-, Technik- oder Archivraum", 7, 18, 250),
    schedule("dataCentre2018", "A.21", "Data centre", "Rechenzentrum", 0, 24, 365),
    schedule("industrialHeavyWork2018", "A.22.1", "Industrial hall, heavy work", "Gewerbehalle mit schwerer Arbeit", 7, 16, 230),
    schedule("industrialMediumWork2018", "A.22.2", "Industrial hall, moderate work", "Gewerbehalle mit mittelschwerer Arbeit", 7, 16, 230),
    schedule("industrialLightWork2018", "A.22.3", "Industrial hall, light work", "Gewerbehalle mit leichter Arbeit", 7, 16, 230),
    schedule("spectatorArea2018", "A.23", "Spectator area", "Zuschauerbereich", 19, 23, 250),
    schedule("theatreFoyer2018", "A.24", "Theatre foyer", "Theaterfoyer", 19, 23, 250),
    schedule("theatreStage2018", "A.25", "Theatre stage", "Theaterbühne", 13, 23, 250),
    schedule("exhibitionAndCongress2018", "A.26", "Trade fair or conference venue", "Messe- oder Kongressbereich", 9, 18, 150),
    schedule("museumConservation2018", "A.27", "Museum or exhibition space with conservation requirements", "Museum oder Ausstellung mit konservatorischen Anforderungen", 10, 18, 250),
    schedule("libraryReading2018", "A.28", "Library reading room", "Bibliothekslesesaal", 8, 20, 300),
    schedule("libraryOpenAccess2018", "A.29", "Library open-shelf area", "Freihandbereich der Bibliothek", 8, 20, 300),
    schedule("libraryStorage2018", "A.30", "Library stacks or storage", "Bibliotheksmagazin oder Depot", 8, 20, 300),
    schedule("sportsHall2018", "A.31", "Sports hall without spectator seating", "Sporthalle ohne Zuschauerbereich", 8, 23, 250),
    schedule("privateCarPark2018", "A.32", "Office or private parking garage", "Parkhaus für Büro- oder Privatnutzung", 7, 18, 250),
    schedule("publicCarPark2018", "A.33", "Public parking garage", "Öffentliches Parkhaus", 9, 24, 365),
    schedule("sauna2018", "A.34", "Sauna area", "Saunabereich", 10, 22, 365),
    schedule("fitness2018", "A.35", "Fitness room", "Fitnessraum", 8, 23, 365),
    schedule("laboratory2018", "A.36", "Laboratory", "Labor", 7, 18, 250),
    schedule("diagnosisTreatment2018", "A.37", "Examination or treatment room", "Untersuchungs- oder Behandlungsraum", 7, 18, 250),
    schedule("specialistCare2018", "A.38", "Specialist care area", "Spezialpflegebereich", 0, 24, 365),
    schedule("generalCareCirculation2018", "A.39", "Circulation of a general ward", "Verkehrsflächen im allgemeinen Pflegebereich", 0, 24, 365),
    schedule("healthcarePractice2018", "A.40", "Medical or therapy practice", "Arzt- oder Therapiepraxis", 8, 18, 250),
    schedule("logisticsHall2018", "A.41", "Warehouse or logistics hall", "Lager- oder Logistikhalle", 0, 24, 365),
];

/// 🔎 Retrieves the exact published profile selected on the zone.
pub fn occupancy_schedule(profile: OccupancyProfile) -> &'static OccupancySchedule {
    let index = match profile {
        OccupancyProfile::IndividualOffice2018 => 0,
        OccupancyProfile::GroupOffice2018 => 1,
        OccupancyProfile::OpenPlanOffice2018 => 2,
        OccupancyProfile::MeetingAndSeminar2018 => 3,
        OccupancyProfile::ServiceCounterHall2018 => 4,
        OccupancyProfile::Retail2018 => 5,
        OccupancyProfile::RefrigeratedFoodRetail2018 => 6,
        OccupancyProfile::SchoolClassroom2018 => 7,
        OccupancyProfile::LectureHallAuditorium2018 => 8,
        OccupancyProfile::PatientBedroom2018 => 9,
        OccupancyProfile::HotelRoom2018 => 10,
        OccupancyProfile::Canteen2018 => 11,
        OccupancyProfile::Restaurant2018 => 12,
        OccupancyProfile::CommercialKitchen2018 => 13,
        OccupancyProfile::KitchenSupport2018 => 14,
        OccupancyProfile::Washrooms2018 => 15,
        OccupancyProfile::OtherOccupiedRoom2018 => 16,
        OccupancyProfile::AncillaryRoom2018 => 17,
        OccupancyProfile::Circulation2018 => 18,
        OccupancyProfile::StorageTechnicalArchive2018 => 19,
        OccupancyProfile::DataCentre2018 => 20,
        OccupancyProfile::IndustrialHeavyWork2018 => 21,
        OccupancyProfile::IndustrialMediumWork2018 => 22,
        OccupancyProfile::IndustrialLightWork2018 => 23,
        OccupancyProfile::SpectatorArea2018 => 24,
        OccupancyProfile::TheatreFoyer2018 => 25,
        OccupancyProfile::TheatreStage2018 => 26,
        OccupancyProfile::ExhibitionAndCongress2018 => 27,
        OccupancyProfile::MuseumConservation2018 => 28,
        OccupancyProfile::LibraryReading2018 => 29,
        OccupancyProfile::LibraryOpenAccess2018 => 30,
        OccupancyProfile::LibraryStorage2018 => 31,
        OccupancyProfile::SportsHall2018 => 32,
        OccupancyProfile::PrivateCarPark2018 => 33,
        OccupancyProfile::PublicCarPark2018 => 34,
        OccupancyProfile::Sauna2018 => 35,
        OccupancyProfile::Fitness2018 => 36,
        OccupancyProfile::Laboratory2018 => 37,
        OccupancyProfile::DiagnosisTreatment2018 => 38,
        OccupancyProfile::SpecialistCare2018 => 39,
        OccupancyProfile::GeneralCareCirculation2018 => 40,
        OccupancyProfile::HealthcarePractice2018 => 41,
        OccupancyProfile::LogisticsHall2018 => 42,
    };
    &OCCUPANCY_SCHEDULES[index]
}

/// ⏱️ Start and end hours, annual days and scheduled occupancy hours.
pub fn occupancy_hours(profile: OccupancyProfile) -> (u16, u16, u16, u32) {
    let schedule = occupancy_schedule(profile);
    (schedule.start_hour, schedule.end_hour, schedule.days_per_year, schedule.annual_hours())
}
