#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scope {
    //Calendar
    Calendar,
    CalendarEvents,
    CalendarEventsReadonly,
    CalendarReadOnly,
    CalendarAppCreated,
    CalendarEventsFreeBusy,
    CalendarEventsOwned,
    CalendarEventsOwnedReadonly,
    CalendarEventsPublicReadonly,
    //Tasks
    TasksReadOnly,
    Tasks,
    //gmail
    Mail,
    MailModify,
    MailReadonly,
    MailMetadata,
    MailCompose,
    MailSend,
    MailInsert,
    MailLabels,
    //Drive
    Drive,
    DriveFile,
    DriveReadonly,
    DriveAppdata,
    DriveMetadata,
    DriveMetadataReadonly,
    DrivePhotosReadonly,
    DriveAppsReadonly,
    DriveMeetReadonly,
    DriveScripts,
    //Keep
    Keep,
    KeepReadonly,
}

impl Scope {
    pub fn as_str(&self) -> &'static str {
        match self {
            //Calendar
            Scope::Calendar => "https://www.googleapis.com/auth/calendar",
            Scope::CalendarEventsReadonly => {
                "https://www.googleapis.com/auth/calendar.events.readonly"
            }
            Scope::CalendarAppCreated => "https://www.googleapis.com/auth/calendar.app.created",
            Scope::CalendarEventsFreeBusy => {
                "https://www.googleapis.com/auth/calendar.events.freebusy"
            }
            Scope::CalendarEventsOwned => "https://www.googleapis.com/auth/calendar.events.owned",
            Scope::CalendarEventsOwnedReadonly => {
                "https://www.googleapis.com/auth/calendar.events.owned.readonly"
            }
            Scope::CalendarEventsPublicReadonly => {
                "https://www.googleapis.com/auth/calendar.events.public.readonly"
            }
            Scope::CalendarReadOnly => "https://www.googleapis.com/auth/calendar.readonly",
            Scope::CalendarEvents => "https://www.googleapis.com/auth/calendar.events",
            //Tasks
            Scope::TasksReadOnly => "https://www.googleapis.com/auth/tasks.readonly",
            Scope::Tasks => "https://www.googleapis.com/auth/tasks",
            //GMAIL
            Scope::Mail => "https://mail.google.com/",
            Scope::MailModify => "https://www.googleapis.com/auth/gmail.modify",
            Scope::MailReadonly => "https://www.googleapis.com/auth/gmail.readonly",
            Scope::MailMetadata => "https://www.googleapis.com/auth/gmail.metadata",
            Scope::MailCompose => "https://www.googleapis.com/auth/gmail.compose",
            Scope::MailSend => "https://www.googleapis.com/auth/gmail.send",
            Scope::MailInsert => "https://www.googleapis.com/auth/gmail.insert",
            Scope::MailLabels => "https://www.googleapis.com/auth/gmail.labels",
            //Drive
            Scope::Drive => "https://www.googleapis.com/auth/drive",
            Scope::DriveFile => "https://www.googleapis.com/auth/drive.file",
            Scope::DriveReadonly => "https://www.googleapis.com/auth/drive.readonly",
            Scope::DriveAppdata => "https://www.googleapis.com/auth/drive.appdata",
            Scope::DriveMetadata => "https://www.googleapis.com/auth/drive.metadata",
            Scope::DriveMetadataReadonly => {
                "https://www.googleapis.com/auth/drive.metadata.readonly"
            }
            Scope::DrivePhotosReadonly => "https://www.googleapis.com/auth/drive.photos.readonly",
            Scope::DriveAppsReadonly => "https://www.googleapis.com/auth/drive.apps.readonly",
            Scope::DriveMeetReadonly => "https://www.googleapis.com/auth/drive.meet.readonly",
            Scope::DriveScripts => "https://www.googleapis.com/auth/drive.scripts",
            //Keep
            Scope::Keep => "https://www.googleapis.com/auth/keep",
            Scope::KeepReadonly => "https://www.googleapis.com/auth/keep.readonly",
        }
    }
}
