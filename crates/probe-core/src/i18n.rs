//! Interface text in English (default), Brazilian Portuguese and Spanish.
//! A test guarantees every key has non-empty text in the three languages.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    En,
    PtBr,
    Es,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::En, Lang::PtBr, Lang::Es];

    /// Name of the language in that language, for the picker.
    pub fn label(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::PtBr => "Português",
            Lang::Es => "Español",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::PtBr => "pt-BR",
            Lang::Es => "es",
        }
    }

    pub fn from_code(code: &str) -> Lang {
        Lang::ALL
            .into_iter()
            .find(|l| l.code().eq_ignore_ascii_case(code))
            .unwrap_or_default()
    }
}

impl std::fmt::Display for Lang {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

macro_rules! texts {
    ($($name:ident => [$en:expr, $pt:expr, $es:expr]),* $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Key { $($name),* }

        impl Key {
            pub const ALL: &'static [Key] = &[$(Key::$name),*];
        }

        pub fn t(lang: Lang, key: Key) -> &'static str {
            match key {
                $(Key::$name => match lang { Lang::En => $en, Lang::PtBr => $pt, Lang::Es => $es }),*
            }
        }
    };
}

texts! {
    Tagline => ["The workbench for one request", "A bancada de um pedido", "El banco de trabajo de una petición"],
    Collections => ["Collections", "Coleções", "Colecciones"],
    History => ["History", "Histórico", "Historial"],
    HistoryEmpty => ["Nothing sent yet.", "Nada enviado ainda.", "Nada enviado todavía."],
    Environment => ["Environment", "Ambiente", "Entorno"],
    Variables => ["Variables", "Variáveis", "Variables"],
    VarName => ["name", "nome", "nombre"],
    VarValue => ["value", "valor", "valor"],
    VarSecret => ["secret", "segredo", "secreto"],
    VarAdd => ["Add variable", "Adicionar variável", "Añadir variable"],
    SecretInKeychain => ["stored in the system keychain", "guardado no cofre do sistema", "guardado en el llavero del sistema"],
    SecretNoVault => ["No system keychain available: the secret was not saved.", "Sem cofre do sistema: o segredo não foi gravado.", "Sin llavero del sistema: el secreto no se guardó."],
    SecretSet => ["Set secret", "Definir segredo", "Definir secreto"],
    SecretPlaceholder => ["type the secret value", "digite o valor do segredo", "escribe el valor del secreto"],
    NewRequest => ["New request", "Novo pedido", "Nueva petición"],
    DeleteRequest => ["Remove", "Remover", "Quitar"],
    Method => ["Method", "Método", "Método"],
    Url => ["URL", "URL", "URL"],
    UrlPlaceholder => ["https://… or {{baseUrl}}/path", "https://… ou {{baseUrl}}/caminho", "https://… o {{baseUrl}}/ruta"],
    Send => ["Send", "Enviar", "Enviar"],
    Sending => ["Sending…", "Enviando…", "Enviando…"],
    Headers => ["Headers", "Cabeçalhos", "Cabeceras"],
    HeaderName => ["header", "cabeçalho", "cabecera"],
    HeaderAdd => ["Add header", "Adicionar cabeçalho", "Añadir cabecera"],
    Body => ["Body", "Corpo", "Cuerpo"],
    Response => ["Response", "Resposta", "Respuesta"],
    NoResponse => ["Send a request to see the response here.", "Envie um pedido para ver a resposta aqui.", "Envía una petición para ver la respuesta aquí."],
    Status => ["Status", "Status", "Estado"],
    Time => ["Time", "Tempo", "Tiempo"],
    Size => ["Size", "Tamanho", "Tamaño"],
    CopyCurl => ["Copy as cURL", "Copiar como cURL", "Copiar como cURL"],
    CurlCopied => ["cURL copied (secrets stay as {{variables}}).", "cURL copiado (segredos continuam como {{variáveis}}).", "cURL copiado (los secretos siguen como {{variables}})."],
    ExportTest => ["Export as test", "Exportar como teste", "Exportar como prueba"],
    TestSaved => ["Test cassette saved to {path}.", "Cassete de teste salvo em {path}.", "Casete de prueba guardado en {path}."],
    Import => ["Import", "Importar", "Importar"],
    Export => ["Export", "Exportar", "Exportar"],
    PasteCurl => ["Paste a cURL command", "Cole um comando cURL", "Pega un comando cURL"],
    ImportCurlButton => ["Import cURL", "Importar cURL", "Importar cURL"],
    FilePath => ["File path", "Caminho do arquivo", "Ruta del archivo"],
    ImportPostman => ["Postman v2.1", "Postman v2.1", "Postman v2.1"],
    ImportOpenApi => ["OpenAPI 3.x", "OpenAPI 3.x", "OpenAPI 3.x"],
    ImportProbe => ["Probe collection", "Coleção do Probe", "Colección de Probe"],
    ExportProbe => ["Collection file", "Arquivo de coleção", "Archivo de colección"],
    ExportOpenApi => ["OpenAPI (JSON)", "OpenAPI (JSON)", "OpenAPI (JSON)"],
    Imported => ["Imported {n} request(s) into “{name}”.", "{n} pedido(s) importado(s) em “{name}”.", "{n} petición(es) importada(s) en «{name}»."],
    Exported => ["Saved {path}.", "Salvo em {path}.", "Guardado en {path}."],
    Close => ["Close", "Fechar", "Cerrar"],
    Language => ["Language", "Idioma", "Idioma"],
    ThemeBlueprint => ["Blueprint", "Cianotipo", "Cianotipia"],
    ThemeDaylight => ["Daylight", "Luz do dia", "Luz de día"],
    EchoStart => ["Start local echo server", "Iniciar servidor de eco local", "Iniciar servidor de eco local"],
    EchoStop => ["Stop echo server", "Parar servidor de eco", "Detener servidor de eco"],
    EchoRunning => ["Echo server on {addr}", "Servidor de eco em {addr}", "Servidor de eco en {addr}"],
    EchoHint => ["Demo requests only reach this local server, never the internet.", "Os pedidos de demonstração só chegam a este servidor local, nunca à internet.", "Las peticiones de demostración solo llegan a este servidor local, nunca a internet."],
    DemoCollection => ["Demo store", "Loja de demonstração", "Tienda de demostración"],
    ErrUndefinedVariable => ["Variable {name} is not defined.", "A variável {name} não está definida.", "La variable {name} no está definida."],
    ErrVault => ["The system keychain is unavailable.", "O cofre do sistema não está disponível.", "El llavero del sistema no está disponible."],
    ErrTransport => ["Could not complete the request: {detail}", "Não foi possível concluir o pedido: {detail}", "No se pudo completar la petición: {detail}"],
    ErrUrl => ["Only http:// and https:// URLs can be sent.", "Só URLs http:// e https:// podem ser enviadas.", "Solo se pueden enviar URL http:// y https://."],
    ErrDocument => ["Invalid document: {detail}", "Documento inválido: {detail}", "Documento no válido: {detail}"],
    ErrUnsupported => ["Not supported: {detail}", "Sem suporte: {detail}", "No compatible: {detail}"],
    ErrCurl => ["Invalid cURL: {detail}", "cURL inválido: {detail}", "cURL no válido: {detail}"],
    ErrIo => ["File error: {detail}", "Erro de arquivo: {detail}", "Error de archivo: {detail}"],
    DeleteTitle => ["Remove this request?", "Remover este pedido?", "¿Quitar esta petición?"],
    DeleteBody => ["It leaves the collection. Its history entries stay. This cannot be undone.", "Ele sai da coleção. As entradas do histórico continuam. Não dá para desfazer.", "Sale de la colección. Las entradas del historial se mantienen. No se puede deshacer."],
    Cancel => ["Cancel", "Cancelar", "Cancelar"],
    CollectionName => ["Collection", "Coleção", "Colección"],
}

/// Replaces `{key}` placeholders in a translated text.
pub fn fill(text: &str, values: &[(&str, &str)]) -> String {
    values.iter().fold(text.to_owned(), |acc, (key, value)| {
        acc.replace(&format!("{{{key}}}"), value)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_is_translated_in_every_language() {
        for key in Key::ALL {
            for lang in Lang::ALL {
                assert!(!t(lang, *key).trim().is_empty(), "{key:?} / {lang:?}");
            }
        }
    }

    #[test]
    fn portuguese_and_spanish_are_not_copies_of_english_where_they_should_not_be() {
        let same_everywhere = [
            Key::Url,
            Key::Status,
            Key::ImportPostman,
            Key::ImportOpenApi,
            Key::ExportOpenApi,
            Key::VarValue,
            Key::CopyCurl,
            Key::ImportCurlButton,
            Key::Send,
            Key::Import,
            Key::Export,
            Key::Variables,
        ];
        let untranslated = Key::ALL
            .iter()
            .filter(|k| !same_everywhere.contains(k))
            .filter(|k| {
                t(Lang::En, **k) == t(Lang::PtBr, **k) || t(Lang::En, **k) == t(Lang::Es, **k)
            })
            .count();
        assert_eq!(untranslated, 0);
    }

    #[test]
    fn placeholders_survive_in_every_language() {
        for lang in Lang::ALL {
            assert!(
                t(lang, Key::Imported).contains("{n}") && t(lang, Key::Imported).contains("{name}")
            );
            assert!(t(lang, Key::ErrUndefinedVariable).contains("{name}"));
        }
        assert_eq!(fill("a {x} b", &[("x", "1")]), "a 1 b");
    }

    #[test]
    fn language_codes_round_trip() {
        for lang in Lang::ALL {
            assert_eq!(Lang::from_code(lang.code()), lang);
        }
        assert_eq!(Lang::from_code("fr"), Lang::En);
    }
}
