async function sleep(ms) {
    return new Promise(resolve => setTimeout(resolve, ms));
}
function convertAttributeToCssText(attribute) {
    if (typeof attribute === 'string') {
        return attribute;
    } else if (attribute && typeof attribute == 'object' && !Array.isArray(attribute)) {
        return Object.keys(attribute).map(key => {
            return `${convertCamelCaseToKebabCase(key)}:${attribute[key]}`
        }).join(';') + ';';
    }
}
function convertAttributeToClassName(attribute) {
    if (typeof attribute === 'string') {
        return attribute;
    } else if (Array.isArray(attribute)) {
        return attribute.join(' ');
    } else {
        return null;
    }
}
function convertCamelCaseToKebabCase(str) {
    return str.replace(/[A-Z]/g, (match) => {
        return '-' + match.toLowerCase();
    })
}
