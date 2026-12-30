//! The order here controls category pages and previous/next navigation.
//! Every entry must also have an exhaustive match arm in the live preview.
use Component as C;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Group {
    Actions,
    Forms,
    Navigation,
    Display,
    Feedback,
    Overlays,
    Data,
    Layout,
    Media,
}

pub const GROUPS: [Group; 9] = [
    Group::Actions,
    Group::Forms,
    Group::Navigation,
    Group::Display,
    Group::Feedback,
    Group::Overlays,
    Group::Data,
    Group::Layout,
    Group::Media,
];

impl Group {
    pub fn name(self) -> &'static str {
        match self {
            Self::Actions => "Actions",
            Self::Forms => "Forms",
            Self::Navigation => "Navigation",
            Self::Display => "Display",
            Self::Feedback => "Feedback",
            Self::Overlays => "Overlays",
            Self::Data => "Data & dates",
            Self::Layout => "Layout",
            Self::Media => "Media",
        }
    }

    pub fn members(self) -> impl Iterator<Item = C> {
        ALL.iter().copied().filter(move |c| c.group() == self)
    }
}

// Keep type spelling, API links and palette results in sync without a second list.
macro_rules! catalog {
    ($($group:ident { $($kind:ident : $hint:literal),+ $(,)? })+) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
        pub enum Component { $($($kind,)+)+ }

        pub const ALL: &[C] = &[$($(C::$kind,)+)+];

        impl Component {
            pub fn name(self) -> &'static str {
                match self { $($(C::$kind => stringify!($kind),)+)+ }
            }
            pub fn group(self) -> Group {
                match self { $($(C::$kind => Group::$group,)+)+ }
            }
            pub fn hint(self) -> &'static str {
                match self { $($(C::$kind => $hint,)+)+ }
            }
        }
    };
}

catalog! {
    Actions {
        Button: "Try each treatment. The counter tracks activations, including Enter and Space.",
        ButtonGroup: "Choose a view. The selected option belongs to the parent view.",
        Clipboard: "Copy the Cargo command for launching this example.",
        Dropdown: "Pick a destination with the mouse or arrow keys.",
        MegaMenu: "Choose a destination from a multi-column menu.",
        SpeedDial: "Open the quick actions and choose a destination.",
        ContextMenu: "Right-click the preview to open its contextual actions.",
        CommandPalette: "Search the entire catalog and jump to a component.",
        MenuBar: "Open the View menu and select a workspace.",
        Toolbar: "Change the preview zoom or restore its original scale.",
    }
    Forms {
        InputField: "Edit the name and press Enter to commit it.",
        FloatingLabel: "Type an address to lift the label. Try leaving out the @ sign.",
        PasswordInput: "Use sample text only. The validator checks for eight characters.",
        SearchInput: "Search the sample collection by name. Clear the field to see all matches.",
        NumberInput: "Use the stepper or enter a number from 1 to 12.",
        PhoneInput: "Change the calling code separately from the local number.",
        Textarea: "Enter adds a line. Ctrl or Cmd plus Enter saves the note in memory.",
        RichTextEditor: "Select text and try bold, italic or underline.",
        Checkbox: "Choose any combination of formats.",
        Radio: "Choose one export scale at a time.",
        Toggle: "Each switch holds its own value until you close Studio.",
        Range: "Drag the thumb or use the arrow keys to adjust opacity.",
        Select: "Choose a value from the list.",
        Combobox: "Type part of a color name and press Enter to choose a match.",
        MultiSelect: "Choose multiple colors. Selections retain their original indices.",
        TagInput: "Type a label and press Enter. Remove a tag with its close button.",
        ColorPicker: "Select a swatch to see its hex value.",
        FileInput: "Choose one or more files. This preview only displays their names.",
    }
    Navigation {
        Tabs: "Switch between three views of the same collection.",
        SegmentedControl: "Change layout with a single compact control.",
        Breadcrumb: "Choose an ancestor to return to that folder.",
        Pagination: "Navigate records five at a time.",
        Accordion: "Expand each question independently.",
        Stepper: "Move between the three stages of a draft.",
        ListGroup: "Pick a collection to update the current destination.",
        Sidebar: "Change folders with icon and text entries.",
        Navbar: "Select a section in the branded navigation bar.",
        BottomNavigation: "Use the navigation bar to move between destinations.",
    }
    Display {
        Avatar: "Initials come from the first and last names. Dots show availability.",
        Badge: "Combine a semantic tone with rounded corners and an optional status dot.",
        Card: "Combine artwork, text and actions in a padded surface.",
        Kbd: "These keycaps describe the shortcuts available in Studio.",
        Skeleton: "Switch between placeholder shapes and the finished profile.",
        ChatBubble: "Compare incoming and outgoing messages with timestamps.",
        Timeline: "Show an ordered sequence of events with different tones.",
        Footer: "Combine a supporting caption with a working action.",
        Jumbotron: "Wrap an introduction and an action in a prominent surface.",
        CodeBlock: "Copy the example without the line numbers.",
    }
    Feedback {
        Progress: "Adjust the first bar and compare three semantic colors.",
        Rating: "Pick a star to update the score.",
        Alert: "Dismiss the message, then restore it.",
        Banner: "Close and restore the announcement.",
        Toast: "Dismiss the confirmation or display it again.",
        Spinner: "Pause and restart the loading animation.",
        Indicator: "Adjust the unread count shown by the indicator.",
        StatusBar: "Compare the compact status display at different zoom levels.",
        NotificationCenter: "Dismiss individual notices, clear the list or restore the samples.",
    }
    Overlays {
        Modal: "Open a focused dialog. Escape closes it and returns focus.",
        Drawer: "Open the side panel and change the shared folder selection.",
        Popover: "Click the trigger to reveal additional context.",
        Tooltip: "Hover over the label to reveal its short explanation.",
    }
    Data {
        Table: "Compare a small set of fixed records in striped rows.",
        DataTable: "Sort by either heading, then select a record from 100,000 generated rows.",
        TreeView: "Expand the source folder and select a file.",
        VirtualList: "Scroll through 10,000 revisions generated on demand.",
        PropertyGrid: "Edit the project properties directly in the inspector.",
        Datepicker: "Select a calendar day or navigate to another month.",
        Timepicker: "Set the hour and minute in 15-minute increments.",
        Calendar: "Pick a date. Markers indicate scheduled events.",
        DateRangePicker: "Choose a start and end date. The calendars enforce the correct order.",
    }
    Layout {
        SplitPane: "Drag the divider to resize the two panes.",
        DockPanel: "Show or hide a docked inspector on the right.",
        Divider: "Separate stacked sections with a labeled rule.",
        Separator: "Group related actions with a vertical separator.",
        ScrollArea: "Scroll within the fixed-height region.",
    }
    Media {
        Carousel: "Use the arrows or dots to explore three original landscapes.",
        Gallery: "View a set of illustrations arranged in equal columns.",
        DeviceMockup: "Preview content inside a phone frame.",
        QrCode: "This locally encoded QR code points to the project on GitHub.",
        Video: "Preview the built-in slideshow or open a local video with the video feature.",
    }
}

pub const FEATURED: [C; 6] = [
    C::Button,
    C::Badge,
    C::Toggle,
    C::Carousel,
    C::Progress,
    C::Avatar,
];

impl Component {
    pub fn title(self) -> String {
        let mut title = String::new();
        for ch in self.name().chars() {
            if !title.is_empty() && ch.is_uppercase() {
                title.push(' ');
            }
            title.push(ch);
        }
        if self == C::QrCode {
            "QR Code".to_string()
        } else {
            title
        }
    }

    /// Both 'richtext' and 'rich text' should find RichTextEditor.
    pub fn matches(self, needle: &str) -> bool {
        let normalized = |s: &str| {
            s.chars()
                .filter(char::is_ascii_alphanumeric)
                .map(|c| c.to_ascii_lowercase())
                .collect::<String>()
        };
        let needle = normalized(needle);
        normalized(self.name()).contains(&needle)
            || normalized(self.group().name()).contains(&needle)
    }

    pub fn needs_width(self) -> bool {
        matches!(
            self,
            C::DateRangePicker
                | C::DataTable
                | C::DockPanel
                | C::SplitPane
                | C::Video
                | C::Navbar
                | C::BottomNavigation
                | C::Jumbotron
                | C::Stepper
                | C::Pagination
                | C::Gallery
                | C::CodeBlock
                | C::Toolbar
                | C::PropertyGrid
        )
    }
}
