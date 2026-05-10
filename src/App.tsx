import { Button } from '@/components/ui/button'

function App() {
  return (
    <div className="flex min-h-screen flex-col items-center justify-center gap-4 bg-background text-foreground">
      <p className="text-sm text-muted-foreground">mankr origami</p>
      <Button type="button" variant="default">
        shadcn ready
      </Button>
    </div>
  )
}

export default App
