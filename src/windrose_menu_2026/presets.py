"""Named sample presets. Values are examples for the write-up."""

PRESETS = {
    'Weather Notes': 'Preset Weather Notes on the Windrose page.',
    'Island Route': 'Preset Island Route on the Windrose page.',
    'Crew List': 'Preset Crew List on the Windrose page.',
}


def names():
    return list(PRESETS)


def get(name):
    return PRESETS[name]
# 6w8p-18ed
