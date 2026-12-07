// Reading an Obsidian vault from the folder picker.
//
// A vault is an ordinary folder of markdown files. Everything Obsidian adds
// on top of that lives in dot-folders beside the notes: `.obsidian` holds the
// app's own configuration and plugins, `.trash` holds deleted notes. Neither
// is a note, and neither should ever be offered as something to type.
//
// The browser gives a folder as a flat FileList with `webkitRelativePath` set
// on each entry, so the folder structure has to be read back off the paths.
// Nothing is uploaded: the files are read in the page, the same way a single
// picked file already is.

const NOTE_EXTENSIONS = new Set(['md', 'markdown']);

function pathOf(file) {
    return file.webkitRelativePath || file.name || '';
}

/// True if the path is a note rather than vault machinery. Any segment that
/// starts with a dot is skipped, which covers `.obsidian` and `.trash`
/// together with anything else the user keeps hidden in there.
export function isVaultNote(path) {
    const segments = path.split('/');
    if (segments.some(s => s.startsWith('.'))) return false;
    const ext = segments[segments.length - 1].split('.').pop().toLowerCase();
    return NOTE_EXTENSIONS.has(ext);
}

/// True if the picked folder is really a vault, rather than any folder that
/// happens to hold markdown. `.obsidian` is what makes a folder a vault.
export function looksLikeVault(files) {
    return Array.from(files).some(f => pathOf(f).split('/').includes('.obsidian'));
}

/// The notes in a picked folder, in path order so a vault with a folder
/// structure reads in the order it is organised rather than at random.
///
/// `name` is the note's title as Obsidian shows it - the filename without its
/// extension. `path` keeps the folder it came from, because two folders in
/// one vault very often hold a note of the same name.
export function collectNotes(files) {
    return Array.from(files)
        .map(file => ({ file, path: pathOf(file) }))
        .filter(n => isVaultNote(n.path))
        .sort((a, b) => a.path.localeCompare(b.path))
        .map(n => {
            const segments = n.path.split('/');
            const filename = segments[segments.length - 1];
            return {
                file: n.file,
                path: n.path,
                name: filename.replace(/\.(md|markdown)$/i, ''),
                // The folder inside the vault, without the vault's own name.
                folder: segments.slice(1, -1).join('/'),
            };
        });
}
